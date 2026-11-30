# -*- coding: utf-8 -*-
"""T065 基准：`sep check --all` 与等效 Python 门禁集的 P50／P95／峰值内存。

固定平台＝本机 Windows；固定输入＝当前提交（脚本记录 HEAD）。Python 基线只跑
Rust 已迁移的同一组八门，并行度取 check_all.py 的 max_workers=4（等效编排），
避免把未迁移门禁计入比较。峰值内存：Rust 取 sep 进程 PeakWorkingSetSize；
Python 取同时存活的各门禁子进程 PeakWorkingSetSize 之和（编排进程不计）。

用法:
  python tools/bench_check_all.py [--runs 9] [--warmup 1]
输出: 人读摘要走 stdout；JSON 写 specs/064-flow-spec-audit/results/t065-bench.json
"""

import argparse
import ctypes
import json
import math
import os
import statistics
import subprocess
import sys
import threading
import time
from concurrent.futures import ThreadPoolExecutor
from ctypes import wintypes
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8")
ROOT = Path(__file__).resolve().parent.parent
SEP = ROOT / "sep-core" / "target" / "release" / ("sep.exe" if os.name == "nt" else "sep")
OUT = ROOT / "specs" / "064-flow-spec-audit" / "results" / "t065-bench.json"

# 与 Rust `checks::all::jobs()` 一一对应的 Python 实现（顺序同 Rust）。
PY_GATES = [
    ("doc-size", ["tools/check_doc_size.py"]),
    ("junk", ["tools/check_junk.py"]),
    ("quotes", ["tools/check_quotes.py"]),
    ("stages", ["tools/check_stages.py"]),
    ("catalog", ["tools/check_catalog_network.py", "--gate"]),
    ("pairs", ["tools/check_pairs.py", "--gate", "--all"]),
    ("summary", ["tools/check_summary.py"]),
    ("taskfile", ["tools/check_taskfile_invariant.py", "--strict"]),
]


class PROCESS_MEMORY_COUNTERS(ctypes.Structure):
    _fields_ = [
        ("cb", wintypes.DWORD),
        ("PageFaultCount", wintypes.DWORD),
        ("PeakWorkingSetSize", ctypes.c_size_t),
        ("WorkingSetSize", ctypes.c_size_t),
        ("QuotaPeakPagedPoolUsage", ctypes.c_size_t),
        ("QuotaPagedPoolUsage", ctypes.c_size_t),
        ("QuotaPeakNonPagedPoolUsage", ctypes.c_size_t),
        ("QuotaNonPagedPoolUsage", ctypes.c_size_t),
        ("PagefileUsage", ctypes.c_size_t),
        ("PeakPagefileUsage", ctypes.c_size_t),
    ]


if os.name == "nt":
    _kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
    _psapi = ctypes.WinDLL("psapi", use_last_error=True)
    _kernel32.OpenProcess.restype = wintypes.HANDLE
    _kernel32.OpenProcess.argtypes = [wintypes.DWORD, wintypes.BOOL, wintypes.DWORD]
    _kernel32.CloseHandle.argtypes = [wintypes.HANDLE]
    _psapi.GetProcessMemoryInfo.argtypes = [
        wintypes.HANDLE,
        ctypes.POINTER(PROCESS_MEMORY_COUNTERS),
        wintypes.DWORD,
    ]

    def peak_bytes(pid):
        # PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_VM_READ
        handle = _kernel32.OpenProcess(0x1000 | 0x0010, False, pid)
        if not handle:
            return 0
        try:
            counters = PROCESS_MEMORY_COUNTERS()
            counters.cb = ctypes.sizeof(counters)
            if not _psapi.GetProcessMemoryInfo(
                handle, ctypes.byref(counters), counters.cb
            ):
                return 0
            return int(counters.PeakWorkingSetSize)
        finally:
            _kernel32.CloseHandle(handle)

else:

    def peak_bytes(pid):
        try:
            with open(f"/proc/{pid}/status", encoding="ascii") as fh:
                for line in fh:
                    if line.startswith("VmHWM:"):
                        return int(line.split()[1]) * 1024
        except OSError:
            return 0
        return 0


class Registry:
    """记录当前存活的子进程 PID；采样线程累加其峰值工作集。"""

    def __init__(self):
        self._lock = threading.Lock()
        self._pids = set()
        self.peak = 0

    def add(self, pid):
        with self._lock:
            self._pids.add(pid)

    def remove(self, pid):
        with self._lock:
            self._pids.discard(pid)

    def sample(self):
        with self._lock:
            pids = list(self._pids)
        total = sum(peak_bytes(pid) for pid in pids)
        if total > self.peak:
            self.peak = total


def _sampler(registry, stop, interval=0.01):
    while not stop.is_set():
        registry.sample()
        stop.wait(interval)


def run_rust():
    registry = Registry()
    stop = threading.Event()
    thread = threading.Thread(target=_sampler, args=(registry, stop), daemon=True)
    thread.start()
    started = time.perf_counter()
    proc = subprocess.Popen(
        [str(SEP), "--json", "--root", str(ROOT), "check", "--all"],
        cwd=ROOT,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
    )
    registry.add(proc.pid)
    try:
        out, err = proc.communicate()
    finally:
        registry.remove(proc.pid)
    wall = time.perf_counter() - started
    stop.set()
    thread.join()
    if proc.returncode != 0:
        raise RuntimeError(f"sep check --all 退出 {proc.returncode}: {err.decode('utf-8', 'replace')[-800:]}")
    data = json.loads(out.decode("utf-8"))["data"]
    if data["failed"]:
        raise RuntimeError(f"sep check --all 有失败项：{data['checks']}")
    return wall, registry.peak, len(data["checks"])


def run_python():
    registry = Registry()
    stop = threading.Event()
    thread = threading.Thread(target=_sampler, args=(registry, stop), daemon=True)
    thread.start()

    def gate(name, argv):
        proc = subprocess.Popen(
            [sys.executable, *argv],
            cwd=ROOT,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
        )
        registry.add(proc.pid)
        try:
            out, err = proc.communicate()
        finally:
            registry.remove(proc.pid)
        if proc.returncode != 0:
            tail = (out + err).decode("utf-8", "replace")[-800:]
            raise RuntimeError(f"{name} 退出 {proc.returncode}: {tail}")

    started = time.perf_counter()
    with ThreadPoolExecutor(max_workers=4) as pool:
        futures = [pool.submit(gate, name, argv) for name, argv in PY_GATES]
        for future in futures:
            future.result()
    wall = time.perf_counter() - started
    stop.set()
    thread.join()
    return wall, registry.peak, len(PY_GATES)


def percentile(values, q):
    ordered = sorted(values)
    pos = (len(ordered) - 1) * q
    low = math.floor(pos)
    high = math.ceil(pos)
    if low == high:
        return ordered[low]
    return ordered[low] + (ordered[high] - ordered[low]) * (pos - low)


def summarize(walls, peaks):
    return {
        "wall_ms": {
            "p50": round(percentile(walls, 0.50) * 1000, 1),
            "p95": round(percentile(walls, 0.95) * 1000, 1),
            "min": round(min(walls) * 1000, 1),
            "max": round(max(walls) * 1000, 1),
            "mean": round(statistics.fmean(walls) * 1000, 1),
        },
        "peak_mb": round(max(peaks) / (1024 * 1024), 2),
    }


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("--runs", type=int, default=9)
    ap.add_argument("--warmup", type=int, default=1)
    args = ap.parse_args(argv)

    if not SEP.is_file():
        print(f"缺二进制：{SEP}（先 cargo build --release）", file=sys.stderr)
        return 2
    head = subprocess.run(
        ["git", "rev-parse", "HEAD"], cwd=ROOT, capture_output=True, text=True
    ).stdout.strip()

    for i in range(args.warmup):
        print(f"预热 {i + 1}/{args.warmup}", file=sys.stderr)
        run_rust()
        run_python()

    rust_walls, rust_peaks = [], []
    py_walls, py_peaks = [], []
    for i in range(args.runs):
        wall, peak, count = run_rust()
        rust_walls.append(wall)
        rust_peaks.append(peak)
        print(f"rust {i + 1}/{args.runs}: {wall * 1000:.0f} ms, {peak / 1048576:.1f} MB, {count} 项", file=sys.stderr)
        wall, peak, count = run_python()
        py_walls.append(wall)
        py_peaks.append(peak)
        print(f"python {i + 1}/{args.runs}: {wall * 1000:.0f} ms, {peak / 1048576:.1f} MB, {count} 项", file=sys.stderr)

    rust = summarize(rust_walls, rust_peaks)
    python = summarize(py_walls, py_peaks)
    report = {
        "task": "T065",
        "platform": f"{os.name}-{sys.platform}",
        "head": head,
        "runs": args.runs,
        "warmup": args.warmup,
        "gate_set": [name for name, _ in PY_GATES],
        "python_merge": "ThreadPoolExecutor(max_workers=4)，同 check_all.py",
        "rust": rust,
        "python": python,
        "ratio": {
            "wall_p50": round(python["wall_ms"]["p50"] / rust["wall_ms"]["p50"], 2),
            "wall_p95": round(python["wall_ms"]["p95"] / rust["wall_ms"]["p95"], 2),
            "peak_mb": round(python["peak_mb"] / rust["peak_mb"], 2),
        },
    }
    OUT.parent.mkdir(parents=True, exist_ok=True)
    resolved = OUT.resolve()
    resolved.relative_to((ROOT / "specs" / "064-flow-spec-audit" / "results").resolve())
    resolved.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8", newline="\n")

    print(json.dumps(report, ensure_ascii=False, indent=2))
    return 0


if __name__ == "__main__":
    sys.exit(main())

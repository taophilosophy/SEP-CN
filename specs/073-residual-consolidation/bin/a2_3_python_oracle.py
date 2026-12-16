"""073-A2.3 差异逐件判断用：以当前工作树 Python 转换器为 oracle，
在内存中捕获 en/ 主件与补充材料输出（不写盘）。并行按词条分批。"""

import concurrent.futures
import json
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT))
sys.path.insert(0, str(ROOT / "tools"))

_Y = {}


def _patched():
    if _Y:
        return _Y
    from tools import yuanwen as yw  # noqa: E402

    yw.update_baseline = lambda slug, patch: None
    yw.writable_path = lambda path: _NullPath()
    _Y["yw"] = yw
    _Y["cap"] = {}
    _Y["real_write"] = yw._write_if_changed

    def fake_write(path, content):
        rel = path.replace("\\", "/")
        idx = rel.find("/en/")
        if idx >= 0:
            rel = rel[idx + 1:]
        _Y["cap"][rel] = content

    yw._write_if_changed = fake_write
    return _Y


class _NullFile:
    def write(self, data):
        return len(data)

    def close(self):
        pass


class _Ctx:
    def __enter__(self):
        return _NullFile()

    def __exit__(self, *exc):
        return False


class _NullPath:
    def open(self, *args, **kwargs):
        return _Ctx()


def work(slug):
    y = _patched()
    y["cap"].clear()
    try:
        res = y["yw"].convert_entry(slug)
        err = res.get("error") if isinstance(res, dict) else None
    except Exception as exc:  # noqa: BLE001
        err = f"{type(exc).__name__}: {exc}"
    return {"slug": slug, "error": err, "files": dict(y["cap"])}


def main():
    entries = json.loads((ROOT / "baseline" / "entries.json").read_text(encoding="utf-8"))
    slugs = [e["slug"] for e in entries.get("entries", [])]
    out = ROOT / "state" / "a2-3-python-outputs.jsonl"
    if len(sys.argv) > 1:
        if sys.argv[1] == "--file":
            manifest = Path(sys.argv[2])
            slugs = [line.strip() for line in manifest.read_text(encoding="utf-8").splitlines() if line.strip()]
        else:
            slugs = sys.argv[1:]
        out = ROOT / "state" / "a2-3-python-probe.jsonl"
    t0 = time.time()
    with out.open("w", encoding="utf-8", newline="\n") as fh, concurrent.futures.ProcessPoolExecutor(
        max_workers=6
    ) as pool:
        for i, item in enumerate(pool.map(work, slugs, chunksize=4), 1):
            fh.write(json.dumps(item, ensure_ascii=False) + "\n")
            if i % 50 == 0:
                print(f"{i}/{len(slugs)} {time.time()-t0:.1f}s", flush=True)
    print("DONE", len(slugs), f"{time.time()-t0:.1f}s", out)


if __name__ == "__main__":
    main()

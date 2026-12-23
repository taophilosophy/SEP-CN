import concurrent.futures
import json
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
BIN = ROOT / "sep-core" / "target" / "release" / "sep.exe"
entries = json.loads((ROOT / "baseline" / "entries.json").read_text(encoding="utf-8"))
slugs = [e["slug"] for e in entries.get("entries", [])]
out_path = ROOT / "state" / "a2-3-norm-outputs.jsonl"
out_path.parent.mkdir(parents=True, exist_ok=True)
if out_path.exists():
    out_path.unlink()


def run(slug: str):
    proc = subprocess.run(
        [str(BIN), "--json", "--root", str(ROOT), "convert", "entry", slug, "--normalize"],
        capture_output=True,
    )
    if proc.returncode != 0:
        return {"slug": slug, "error": proc.stderr.decode("utf-8", "replace")[:300], "rc": proc.returncode}
    try:
        doc = json.loads(proc.stdout)
    except Exception as exc:  # noqa: BLE001
        return {"slug": slug, "error": f"json {exc}: {proc.stdout[:200]!r}", "rc": proc.returncode}
    if not doc.get("ok"):
        return {"slug": slug, "error": "not ok", "exit": doc.get("exit_code")}
    data = doc["data"]
    return {
        "slug": slug,
        "markdown": data["markdown"],
        "supplements": [
            {"base": item["base"], "markdown": item["markdown"]}
            for item in data.get("supplements", [])
        ],
        "written": data.get("written"),
    }


t0 = time.time()
with out_path.open("w", encoding="utf-8", newline="\n") as fh, concurrent.futures.ThreadPoolExecutor(
    max_workers=12
) as pool:
    for idx, res in enumerate(pool.map(run, slugs), 1):
        fh.write(json.dumps(res, ensure_ascii=False) + "\n")
        if idx % 100 == 0:
            print(f"{idx}/{len(slugs)} {time.time() - t0:.1f}s", flush=True)
print("DONE", len(slugs), f"{time.time() - t0:.1f}s", out_path)

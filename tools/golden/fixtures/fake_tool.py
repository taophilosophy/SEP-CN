# -*- coding: utf-8 -*-
"""黄金测试假工具：可切换输出顺序／时间戳／退出码，供正反例使用。"""

import json
import os
import sys


def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else "ok"
    if mode == "exit2":
        return 2
    data = {"b": 1, "a": 2.5, "ts": os.environ.get("FAKE_TS", "0")}
    if os.environ.get("FAKE_ORDER") == "reverse":
        data = dict(reversed(list(data.items())))
    print(json.dumps(data))
    return 0


if __name__ == "__main__":
    sys.exit(main())

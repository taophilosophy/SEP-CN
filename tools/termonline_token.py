# -*- coding: utf-8 -*-
"""术语在线（termonline）localStorage token 解密工具（specs/008 P0 破译辅助）。

站点前端把 token 存成 AES-CBC-PKCS7 密文（见 index-9a01f905.js 的 cacheCipher），
直接读 localStorage 拿到的是密文，发请求会 401「token非法无效」。本工具把
localStorage 密文还原成明文 JWT，供 cnki_query.py --provider termonline-all
的 --token / TERMONLINE_TOKEN 使用。

用法（Windows Git Bash，粘贴时注意换行）:
  python tools/termonline_token.py "99kv1swmfeFwM/..."
  # 或读文件：
  python tools/termonline_token.py --file token_cipher.txt
  # 明文 JWT 打印到 stdout（无换行尾随）

不落盘明文；密文可由用户从浏览器 console 复制，或本脚本 --from-localstorage
（仅在已打开 termonline 页面时经浏览器环境，本机直跑不支持）。
"""

import base64
import binascii
import io
import json
import sys

KEY = "_11111000001111@"  # cacheCipher.key（16 字节，UTF-8）
IV = "@11111000001001_"  # cacheCipher.iv（16 字节，UTF-8，非 base64）

# ---------------- 纯 Python AES-128-CBC 解密（PKCS7） ----------------
# 自包含 S 盒/逆 S 盒，按 FIPS-197 实现。仅解密，够用。

_SBOX = [
    0x63,
    0x7C,
    0x77,
    0x7B,
    0xF2,
    0x6B,
    0x6F,
    0xC5,
    0x30,
    0x01,
    0x67,
    0x2B,
    0xFE,
    0xD7,
    0xAB,
    0x76,
    0xCA,
    0x82,
    0xC9,
    0x7D,
    0xFA,
    0x59,
    0x47,
    0xF0,
    0xAD,
    0xD4,
    0xA2,
    0xAF,
    0x9C,
    0xA4,
    0x72,
    0xC0,
    0xB7,
    0xFD,
    0x93,
    0x26,
    0x36,
    0x3F,
    0xF7,
    0xCC,
    0x34,
    0xA5,
    0xE5,
    0xF1,
    0x71,
    0xD8,
    0x31,
    0x15,
    0x04,
    0xC7,
    0x23,
    0xC3,
    0x18,
    0x96,
    0x05,
    0x9A,
    0x07,
    0x12,
    0x80,
    0xE2,
    0xEB,
    0x27,
    0xB2,
    0x75,
    0x09,
    0x83,
    0x2C,
    0x1A,
    0x1B,
    0x6E,
    0x5A,
    0xA0,
    0x52,
    0x3B,
    0xD6,
    0xB3,
    0x29,
    0xE3,
    0x2F,
    0x84,
    0x53,
    0xD1,
    0x00,
    0xED,
    0x20,
    0xFC,
    0xB1,
    0x5B,
    0x6A,
    0xCB,
    0xBE,
    0x39,
    0x4A,
    0x4C,
    0x58,
    0xCF,
    0xD0,
    0xEF,
    0xAA,
    0xFB,
    0x43,
    0x4D,
    0x33,
    0x85,
    0x45,
    0xF9,
    0x02,
    0x7F,
    0x50,
    0x3C,
    0x9F,
    0xA8,
    0x51,
    0xA3,
    0x40,
    0x8F,
    0x92,
    0x9D,
    0x38,
    0xF5,
    0xBC,
    0xB6,
    0xDA,
    0x21,
    0x10,
    0xFF,
    0xF3,
    0xD2,
    0xCD,
    0x0C,
    0x13,
    0xEC,
    0x5F,
    0x97,
    0x44,
    0x17,
    0xC4,
    0xA7,
    0x7E,
    0x3D,
    0x64,
    0x5D,
    0x19,
    0x73,
    0x60,
    0x81,
    0x4F,
    0xDC,
    0x22,
    0x2A,
    0x90,
    0x88,
    0x46,
    0xEE,
    0xB8,
    0x14,
    0xDE,
    0x5E,
    0x0B,
    0xDB,
    0xE0,
    0x32,
    0x3A,
    0x0A,
    0x49,
    0x06,
    0x24,
    0x5C,
    0xC2,
    0xD3,
    0xAC,
    0x62,
    0x91,
    0x95,
    0xE4,
    0x79,
    0xE7,
    0xC8,
    0x37,
    0x6D,
    0x8D,
    0xD5,
    0x4E,
    0xA9,
    0x6C,
    0x56,
    0xF4,
    0xEA,
    0x65,
    0x7A,
    0xAE,
    0x08,
    0xBA,
    0x78,
    0x25,
    0x2E,
    0x1C,
    0xA6,
    0xB4,
    0xC6,
    0xE8,
    0xDD,
    0x74,
    0x1F,
    0x4B,
    0xBD,
    0x8B,
    0x8A,
    0x70,
    0x3E,
    0xB5,
    0x66,
    0x48,
    0x03,
    0xF6,
    0x0E,
    0x61,
    0x35,
    0x57,
    0xB9,
    0x86,
    0xC1,
    0x1D,
    0x9E,
    0xE1,
    0xF8,
    0x98,
    0x11,
    0x69,
    0xD9,
    0x8E,
    0x94,
    0x9B,
    0x1E,
    0x87,
    0xE9,
    0xCE,
    0x55,
    0x28,
    0xDF,
    0x8C,
    0xA1,
    0x89,
    0x0D,
    0xBF,
    0xE6,
    0x42,
    0x68,
    0x41,
    0x99,
    0x2D,
    0x0F,
    0xB0,
    0x54,
    0xBB,
    0x16,
]
_RSBOX = [0] * 256
for _i, _v in enumerate(_SBOX):
    _RSBOX[_v] = _i

_RCON = [0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80, 0x1B, 0x36, 0x6C, 0xD8]


def _xtime(a):
    a <<= 1
    if a & 0x100:
        a ^= 0x11B
    return a & 0xFF


def _mul(a, b):
    result = 0
    for _ in range(8):
        if b & 1:
            result ^= a
        a = _xtime(a)
        b >>= 1
    return result


def _expand_key(key):
    """AES-128 key expansion：返回 176 字节轮密钥。"""
    nk, nr = 4, 10
    w = [list(key[4 * i : 4 * i + 4]) for i in range(nk)]
    for i in range(nk, 4 * (nr + 1)):
        temp = w[i - 1][:]
        if i % nk == 0:
            temp = temp[1:] + temp[:1]
            temp = [_SBOX[b] for b in temp]
            temp[0] ^= _RCON[i // nk - 1]
        elif nk > 6 and i % nk == 4:
            temp = [_SBOX[b] for b in temp]
        w.append([w[i - nk][j] ^ temp[j] for j in range(4)])
    return [b for word in w for b in word]


def _add_round_key(state, rk, r):
    for i in range(16):
        state[i] ^= rk[r * 16 + i]


def _inv_shift_rows(state):
    """行 r 循环右移 r 位（列式存储：index = col*4 + row）。"""
    s = state[:]
    for r in range(4):
        for c in range(4):
            state[c * 4 + r] = s[((c - r) % 4) * 4 + r]


def _inv_sub_bytes(state):
    for i in range(16):
        state[i] = _RSBOX[state[i]]


def _inv_mix_columns(state):
    for c in range(4):
        i = c * 4
        a0, a1, a2, a3 = state[i], state[i + 1], state[i + 2], state[i + 3]
        state[i] = _mul(a0, 14) ^ _mul(a1, 11) ^ _mul(a2, 13) ^ _mul(a3, 9)
        state[i + 1] = _mul(a0, 9) ^ _mul(a1, 14) ^ _mul(a2, 11) ^ _mul(a3, 13)
        state[i + 2] = _mul(a0, 13) ^ _mul(a1, 9) ^ _mul(a2, 14) ^ _mul(a3, 11)
        state[i + 3] = _mul(a0, 11) ^ _mul(a1, 13) ^ _mul(a2, 9) ^ _mul(a3, 14)


def _aes_decrypt_block(block, rk):
    """解密单个 16 字节块（CBC 模式下逐块调用）。"""
    state = list(block)
    _add_round_key(state, rk, 10)
    for rnd in range(9, 0, -1):
        _inv_shift_rows(state)
        _inv_sub_bytes(state)
        _add_round_key(state, rk, rnd)
        _inv_mix_columns(state)
    _inv_shift_rows(state)
    _inv_sub_bytes(state)
    _add_round_key(state, rk, 0)
    return bytes(state)


def _pkcs7_unpad(data):
    if not data:
        raise ValueError("空密文")
    pad = data[-1]
    if pad < 1 or pad > 16 or data[-pad:] != bytes([pad]) * pad:
        raise ValueError("PKCS7 填充非法")
    return data[:-pad]


def aes_cbc_decrypt(cipher_b64, key=KEY, iv=IV):
    """AES-128-CBC 解密（PKCS7 unpad），cipher_b64 为 CryptoJS 输出的 base64。"""
    key_bytes = key.encode("utf-8")
    iv_bytes = iv.encode("utf-8")
    if len(key_bytes) != 16 or len(iv_bytes) != 16:
        raise ValueError("AES-128 要求 key/iv 各 16 字节")
    try:
        cipher = base64.b64decode(cipher_b64)
    except (binascii.Error, ValueError):
        raise ValueError("密文非合法 base64（请从 localStorage 复制完整值）")
    if len(cipher) % 16 != 0:
        raise ValueError("密文长度非 16 倍数，可能截断")
    rk = _expand_key(key_bytes)
    prev = iv_bytes
    out = bytearray()
    for i in range(0, len(cipher), 16):
        block = cipher[i : i + 16]
        dec = _aes_decrypt_block(block, rk)
        out.extend(bytes(a ^ b for a, b in zip(dec, prev)))
        prev = block
    return _pkcs7_unpad(bytes(out))


def _print_token():
    """输出解密 JSON 的 value（明文 JWT），不带尾随换行，供 shell 捕获。"""
    raw = sys.argv[1]
    if raw.startswith("--file="):
        with open(raw[len("--file=") :], encoding="utf-8") as f:
            raw = f.read().strip()
    plain = aes_cbc_decrypt(raw)
    try:
        payload = json.loads(plain)
        token = payload.get("value")
    except (json.JSONDecodeError, AttributeError):
        token = plain
    if not token:
        raise SystemExit("解密结果无 value 字段：%s" % plain[:200])
    sys.stdout.write(token)


if __name__ == "__main__":
    _print_token()

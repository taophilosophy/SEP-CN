# freewechat 镜像枚举穷尽性记录（2026-12-23）

> 手段：PoW 验证（`GET /pow/challenge` → `sha256(challenge:nonce)` 前导零位 ≥ bits → `POST /pow/verify` 得 `fw_pass`），再逐页抓 `/profile/<biz>` 枚举历史文章标题，筛含「斯坦福／百科／SEP／词条」者。

## 本轮新增枚举 7 个号

| 公众号 | `__biz` | 页数 | 历史文章数 | 含 SEP 标题 | 处理 |
| ---- | ---- | ----: | ----: | ----: | ---- |
| 思与言小组 | `MzA3OTIzNjY0Ng==` | 1 | 14 | 1（感受质） | 已有 `weixin-cn__qualia` 快照，未署译者姓名，pending |
| LLL法学学术前沿 | `MzU0NDQ2MjYyMQ==` | 11 | 320 | 0 | 无 SEP 译文（实验法理学条目不在此号） |
| 南强儿童哲学（厦大） | `MzU4Mjg0MzczNw==` | 1 | 3 | 0 | 无 SEP 译文（儿童哲学条目不在此号） |
| 哲学前沿 philontier | `Mzg4Nzc2Mjg2Ng==` | 17 | 493 | 1（自杀） | 已有 `weixin-cn__suicide` rejected / no_author |
| 政治哲学圆桌／法与交叉学科 | `MzkzMzcxNzY5MQ==` | 14 | 413 | 2（均为活动/征稿，非译文） | 不采用 |
| 法哲学与政治哲学论坛 | `MzI0NzAxNzg5Mg==` | 2 | 34 | 0 | 无 |
| 待核号 | `MzIxNjA2NjMyOA==` | 1 | 0 | 0 | 空 |

## 与此前 P5 枚举合流

- 哲学园（`MjM5MTAyNjcyMA==`）：2,117 篇 → 29 篇 SEP 标题，已全部逐篇处理（15 条升 admitted、5 条存快照、其余为英文原文／非 SEP 正条／无署名）。
- 政治哲学研究（`MzIxOTU5NzE3NA==`）：876 篇（截至 2022-10）→ 1 篇 SEP 标题；其余 2023–2024 译文系列未被 freewechat 收录。

## 结论

freewechat 镜像对本轮可定位的全部公众号已完成穷尽枚举。剩余 52 条 pending 中，36 条 `unreachable` 均为镜像未收录或抓取遇验证页的条目，14 条 `no_affiliation`、2 条 `no_author`；唯一解锁途径是真实 `mp.weixin.qq.com` 原文链接（手机微信「搜一搜」转发或可用凭据检索）。

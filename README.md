# 斯坦福哲学百科全书

[斯坦福哲学百科全书原版目录](zh/SUMMARY.md)

[斯坦福哲学百科全书分类目录](zh/mu-lu-s.md)

## 前言

* [日志与编辑规划](zh/qian-yan/ri-zhi-yu-bian-ji-gui-hua.md)
* [术语表](zh/shu-yu-biao.md)
* [人名表](zh/ren-ming-biao.md)

## 关于

* [编辑信息](zh/guan-yu/bian-ji-xin-xi.md)
* [关于 SEP](zh/guan-yu/guan-yu-sep.md)
* [编委会](zh/guan-yu/bian-wei-hui.md)
* [如何引用 SEP](zh/guan-yu/ru-he-yin-yong-sep.md)
* [特殊字符](zh/guan-yu/te-shu-zi-fu.md)
* [高级工具](zh/guan-yu/gao-ji-gong-ju.md)
* [联系信息](zh/guan-yu/lian-xi-xin-xi.md)

## 词条说明

* 凡是以 `*` 开头的且词条名中 **包含** `— see` 的词条都是指向其他词条的“别名词条”，例如 `*弗朗索瓦-马里‧阿鲁埃——见伏尔泰 Arouet, François-Marie — see Voltaire`，伏尔泰（Voltaire）是其笔名，“弗朗索瓦-马里‧阿鲁埃（François-Marie Arouet）”才是原名，但是实际上两个代表的是一个人。`*弗朗索瓦-马里‧阿鲁埃——见伏尔泰 Arouet, François-Marie — see Voltaire` 实际指向条目——`伏尔泰——Voltaire (J.B. Shank)`
* 凡是以 `*` 开头的且词条名中 **不包含** `— see` 的词条实际上是不存在的。例如 `*非洲哲学 African Philosophy` 实际上并不存在，仅作为母词条标题而出现。
* `*` 只代表当前的词条，不代表下辖的所有条目，凡是特殊词条都会一一标注。例如母词条 `*美学 aesthetics` 不代表美学下面的所有词条都是特殊词条，只有有 `*` 标注的才是特殊词条。
* `*超距作用——见量子力学：量子力学中的超距作用 action at a distance — see quantum mechanics: action at a distance in` 这个词条代表“超距作用”这个词条实际指向“量子力学”这个主目录下的 `量子力学中的超距作用` 这个词条。
* `递归——见递归 recursion — see recursion` 该词条实际不存在，经询问 SEP 编委会得知，该词条为一个梗。即点击后就知道什么是”递归“了。若要了解细节，请参考词条”递归函数“。

## 项目进度

全库处于 **全量重译战役** 期（FR-013）：既有机器翻译正文已清空，各词条正按"抓取基线 → 三审三校"状态机逐条重译。实时进度由 `sep progress` 生成，见 [zh/PROGRESS.md](zh/PROGRESS.md)（自动生成，不手改）。

## 关于斯坦福哲学百科全书

>斯坦福哲学百科全书由世界各地的哲学及相关学科的学者共同创建并维护，是一部不断更新的工具书。
>
>—— 联合主编：Edward N. Zalta 和 Uri Nodelman

## 许可证

[开源地址](https://github.com/taophilosophy/SEP-CN)

本项目许可分层说明：

* **Rust 工具与项目自有治理文本**（`sep-core/`、`rules/`、`specs/` 与根目录治理文件等）：BSD-2-Clause。
* **SEP 英文原文及本项目中文译文**：受 SEP 原许可约束，采用 CC BY-NC-SA 4.0（署名—非商业性使用—相同方式共享）。
* **`translations/` 外部参考译本**：著作权与许可归各自原作者与来源机构所有，不以本仓 BSD 许可授权；来源与许可记录见 `NOTICE`、`REUSE.toml` 与 `baseline/xref/sources.json`。
* **`public/symbols/` 第三方图标**（SEP／InPhO／PhilPapers）：仅作链接标识与归属指称，版权与商标权归各自所有方，不在本项目许可范围内；详见 `LICENSES/LicenseRef-ThirdParty-Icons.txt`。`public/` 其余自有静态资产（`favicon.ico`、`logo.svg`、`og-cover.png`）随项目代码为 BSD-2-Clause。

# 全局勘误表（上游缺陷唯一登记处；ADR-0062，取代 ADR-0038 就地改正线）

**现行口径（2026-11-16 用户裁定，ADR-0062）**：`en/**` **绝对冻结**——与原始网页钉逐字节一致，文字层与格式层变动一律禁止（ADR-0027 最初禁令全面恢复）。缺陷分两路处置：

* **文字层**（拼写、词序、年份、条目增删、结构错位等）：**不进入任何英文派生物**——`en/` 等英文 markdown 与 `html/` 文字保持一致（忠实转换，上游错字照录）；中文译文按正确读法呈现，并在对应位置插入译注（`（译注：上游原文作“…”，系…之误。）`）承载。本表逐条登记缺陷与参考读法。
* **格式层**（标签闭合、属性、注释配对等使 HTML 不可解析的标记问题）：以**补丁**形式登记于补丁池目录正本 `baseline/en-patches/<id>.patch`（一补丁一文件，`INDEX.json` 为生成物；含 `find/replace/expect` 命中计数，失配即该件转换硬失败），由转换层在生成派生物时应用；`en/` 本体仍零改动。当前池 4 条（见 `INDEX.json`），解析唯一实现 Rust `yuanwen::patches`（`sep check en-patches`，`INDEX.json` 由 `sep check en-patches --refresh` 再生）。

纯排版空隙类（`pp.` 后缺空格等）归文字层，只入表、不强求译注。

**历史各节（一至七）**为 ADR-0038 时代“就地改正”的存档凭证：其中所载改正已于 2026-11-16 **全部回退**至原始网页钉字节（分歧账注销转 tombstone，英文镜像忠实重转），仅作缺陷知识与定性依据保留；新条目请按**第八节起的列式**登记，勿沿用“改正”语义。

范围：`en/<slug>/index.html` 的文字缺陷逐条凭证。旧口径（ADR-0038）只收“已核实”四类（排印/OCR 手误、同页自相矛盾、结构错位、占位符可自证）；可争议年份、命名选择、版本标记一律不改，另列“待考”。**命名选择、文体、词序、体例归入“不改”面——2026-11-16 复审确认 yorck 书目 `Renthe-Fink von, Leonhard` 一类属命名选择，已还原。**

## 入表格式（第八节起）

| 列 | 含义 |
| ---- | ---- |
| slug | 词条标识 |
| 位置 | 章节/段落/书目条目定位（可含行号或原串片段） |
| 上游原文 | 原样引串（不改写） |
| 缺陷定性 | ①排印/OCR 手误 ②同页自相矛盾 ③结构错位 ④占位符／或“待考” |
| 参考读法 | 供译文采用或读者参考的正确读法（**不写入 en/**） |
| 中文承载 | 译注落点（节号/句锚）或“纯排版，无需译注” |
| 凭证 | 查证方式与日期（页内对照/库内多数形/联网/工具输出） |

## 一、已改正（2026-11-14，18 处／16 文件）〔2026-11-16 已回退，存档〕

| # | slug | 原串 | 改正 | 依据 |
| ---- | ---- | ---- | ---- | ---- |
| 1 | incompatibilism-theories | `Buckareff, YEAR.` | `Buckareff, 2003.` | 同页正文引 “Feldman and Buckareff [2003]”，期刊卷 112 与 2003 相符 |
| 2 | religious-experience | `exists 3s a metaphysical assertion` | `exists is a metaphysical assertion` | 语境为 “That a transcendent god exists is …”，`3s` 系 `is` 误识 |
| 3 | mathematics-inconsistent | `O.Bueno and O. Limmbo (eds.)` | `O. Bueno and Ø. Linnebo (eds.)` | 该文集编者实为 Otávio Bueno 与 Øystein Linnebo |
| 4 | mathematics-inconsistent | `doi:10.1007/511229-014-0614-2` | `doi:10.1007/s11229-014-0614-2` | Synthese 的 Springer doi 前缀为 `s11229` |
| 5 | mathematics-inconsistent | 正文 `Paris and Sirokfskich (2008)` | `Sirokofskich` | 同页文献条作 “Paris, J., and Sirokofskich, A., 2008” |
| 6 | incommensurability | `(Einstein1949b, 683ff.)` | `(Einstein 1949b, 683ff.)` | 引称体例；同页键为 `einstein-1949b` |
| 7 | molyneux-problem | 正文 `Berchielli 2003` | `Berchielli 2002` | 同页文献条 “Berchielli, L., 2002” |
| 8 | molyneux-problem | 正文 `(Levin 2020)` | `(Levin 2019)` | 同页文献条 “–––, 2019, Locke on Molyneux’s question …” |
| 9 | ibn-ezra | `Crirical Edition` | `Critical Edition` | 拼写 |
| 10 | logic-provability | `Arithmetic Complexiy of Predicate Logics` | `Complexity` | 拼写 |
| 11 | logic-provability | `Cambridh=ge University Press` | `Cambridge University Press` | 排印手误 |
| 12 | logic-provability | `pp.109–130` | `pp. 109–130` | 体例（同页他条均作 `pp. `） |
| 13 | duhem | `Sijthooff and Noordhoff` | `Sijthoff` | 荷兰出版社通行拼写 |
| 14 | al-qudat | `Sufi Pyschology` | `Sufi Psychology` | 拼写 |
| 15 | aesthetics-18th-british | `Shelby-Bigge`（2 处） | `Selby-Bigge` | Hume 编者通行拼写（L. A. Selby-Bigge） |
| 16 | boolalg-math | `Birka&uuml;ser` | `Birkh&auml;user`（Birkhäuser） | 出版社通行拼写 |
| 17 | alcmaeon | `die Alcmeone` / `Accademia Nazionnale dei Lincei` / `Arabic tradtion` | `di Alcmeone` / `Nazionale` / `tradition` | 意大利语与拼写 |
| 18 | redistribution | `Mitchel Selgson` / `O&rsquo;Neil, Martin` | `Mitchell Seligson` / `O’Neill, Martin` | 编者与作者通行拼写（正文作 O’Neill） |
| 19 | lakatos | `Lakatos1978a` | `Lakatos 1978a` | 引称体例 |
| 20 | intellectual-property | 正文 `(Axelrod 198,` | `(Axelrod 1981,` | 文献条作 Axelrod 1981 |
| 21 | intellectual-property | Axelrod 1981 与 1984 同处一个 `<li>`，以 `<br />` 分隔 | 拆为两个 `<li>` | 一条文献一项；旧结构致转换后两条并录为一键 |

（表内 21 行对应 16 个文件、22 处替换，其中美学条两处同名、逻辑条三处。）

## 二、待考未改

| slug | 现象 | 处置理由 |
| ---- | ---- | ---- |
| alcmaeon | 正文引 `Mansfeld (2013, 78, n. 1)`，文献区只有 1975／2014a／2014b | 无法判定 2013 是 2014a 的笔误还是另一未列条目；不擅改 |
| redistribution | 正文 `Scanlon (1981, p. 199)`、`Nagel (1981, p. 201)`，文献条作 1982（Oxford: Blackwell, 206–231） | 1981 与 1982 可能分属原版与重印版，页码亦各自成立；保留正文年份 |
| redistribution | 正文 `Alesina et al. (1999)`，文献条作 2001（NBER WP 7387） | 工作论文与刊行版年份差属常态；保留正文 |
| redistribution | 脚注 [^note-6] 引 “Modigliani and Solow [1989]”，文献区无此条 | 源文引证悬空，无从补 |
| aesthetics-18th-british | 正文 `Hutcheson 1747, 12–13 and 1744, 48`，文献区只有 1742／1747 | 1744 或为该书另一印次，页码 48 与之相联；中文侧按原文保留 1744 |
| aesthetics-18th-british | 正文 `2005/389–391`，文献条作 `389–390 [2005]` | 页码区间互有小差，无可判据；中文侧照录 |
| langer | 文献键五套前缀与内容错位（`eugene-1951a` 实为 Langer 1951a 等） | 属命名体系而非手误，改动面大，另案处理 |
| emotion-Christian-tradition | 正文 `*Grebethed*`（克尔凯郭尔引文中的词） | 疑为 `Gribethed`／`Gribenhed`，无可靠对照译本，不擅改 |

## 三、2026-11-14 续批（偿还途中新增）

| slug | 原串 | 改正 | 依据 |
| ---- | ---- | ---- | ---- |
| agrippa-nettesheim | `Fromman-Holzoobog` / `Memorie Doemicane` | `Frommann-Holzboog` / `Memorie Domenicane` | 出版社与期刊正名 |
| agrippa-nettesheim | `Princenton University\nPress` / `bilioth&egrave;que` / `Geschchte der Kristlicher` / `edited and and\ntranslated` / `Bell,\n1893&ndash;1890` | `Princeton…` / `bibliothèque` / `Geschichte der christlichen` / `edited and translated` / `1890–1893` | 拼写与降序年份区间 |
| marsilius-inghen | `Gr[special-character:uumlndungsrektors` | `Gr&uuml;ndungsrektors` | SEP 页自身坏实体 |
| marsilius-inghen | `[ISA]<em>, Quaestiones…` | `[ISA], <em>Quaestiones…` | 斜体不该含前导逗号 |
| marsilius-inghen | `J.-L- Sol&egrave;re` / `causasalit&eacute;` | `J.-L. Sol&egrave;re` / `causalit&eacute;` | 法语正字 |
| epistemology-evolutionary | `w_i \frasl \overline{w}` / `Kim, Jagwon., 1988` / `”blind-variation…“` / `“ Social learning` | `\frac{p_i\cdot w_i}{\overline{w}}` / `Kim, Jaegwon, 1988` / 引号方向改正 / 去空格 | MathJax 无 \frasl；Jaegwon Kim 通行拼写；引号体例 |
| albert-great | `“’Mathematics…` / `Super</em> <em>Ethica` | 去多余单引号 / 合为一段斜体 | 题名与书名 |
| envy | `Liverwright` / `No&uacute;s` / `Ben Ze'ev`（含 notes.html） | `Liveright` / `No&ucirc;s` / `Ben-Ze'ev` | 出版社、期刊、作者姓氏正名 |
| leibniz-modal | `Dordrect` / `the Freedom on Man` / `( ed.)` / `1978/9` | `Dordrecht` / `the Freedom of Man` / `(ed.)` / `1978/79` | 同页他条式样、书名介词 |
| leibniz-logic-influence | `1849&ndash;1963` / `Publicatons of the Heinri` / `Thomas Ballet` | `1849&ndash;1863` / `Publications of the Henri` / `Thomas Bassett` | Gerhardt 编数学文集实为 1849–1863；OCR 截断与人名手误 |
| leibniz-logic-influence | 正文 `(Erdmann 1840, p. 130)`，文献区无 1840 条（1840 条实为 Trendelenburg《Logische Untersuchungen》） | `(Leibniz 1839/40, p. 130)` | 埃尔德曼版著录作 Leibniz 1839/40，同页自相矛盾（②） |
| scholz | Neurath 1981 条被拆成两条（一条缺篇名与编者） | 合并为 `Gesammelte philosophische und methodologische Schriften, Vol. 2, ed. by R. Haller and H. Rutte` | 结构错位（③） |
| scholz | `Wissenschaften</em>d,; 106` | `Wissenschaften</em>, 106` | HTML 实体错位（①） |
| academic-freedom | `akedemische Freiheit` | `akademische Freiheit` | 德语正字（023 首条审校实证，类①） |
| academic-freedom | `David\nOwewn and Tracy Strong (eds.)` | `David\nOwen and Tracy Strong (eds.)` | David Owen 为韦伯《Vocation Lectures》Hackett 2004 版合编者，Owewn 非词（类①） |
| academic-freedom | `Enyidi Zsolt, 2018` | `Enyedi, Zsolt, 2018` | 已核实：Zsolt Enyedi, *Perspectives on Politics* 16(4) 2018, 1067–74, doi:10.1017/S1537592718002165（类①） |
| action | `Harman 198;1997`（§4.4 引证组） | `Harman 1986;1997` | 同页 §4.5 引 (Harman 1986; 1997)、书目唯一 1980s 条目为 1986，198 为缺位年手误（类①） |
| sophismata | `An Annoted Translation` / `&lsquo;Sophsimata&rsquo;` | `An Annotated Translation` / `&lsquo;Sophismata&rsquo;` | 拼写（①） |
| sophismata | `with E.J, Ashworth` / `Ingenium Publishers,.` / `1977 im Bonn` | `E.J.` / `Publishers.` / `in Bonn` | 标点与介词手误（①） |
| sophismata | `(Acta Philosophica Fennica, 48-2<em>)</em>` | `(Acta Philosophica Fennica, 48-2)` | 斜体标签错位（①） |
| leucippus | `Taylor, C.C.W, 1999a` / `Diels, H and W. Kranz` | `C.C.W.` / `H. and W.` | 缺句点（①） |
| leucippus | `<em>Apeiron</em>, 46 (4)`（同页 `47(3)`） | `46(4)` | 卷期空格体例不一（①） |
| logic-preference | 图 3 `(V_2) (p>q) ∧ (q>r) → q>r` | `→ p>r` | 标签作 transitivity，$A_2$ 同为传递式，同页自相矛盾（②）；中文承载：图 3 句内译注（2026-12-02 递归复校补） |
| logic-preference | `Berlin: Springerd.` / `Makinson David, 1993` | `Berlin: Springer.` / `Makinson, David, 1993` | 出版社拼写与姓名倒置（①） |
| logic-preference | `illustrated by \(V_4\) in the table above` | `in the figure above` | $V_4$ 实见于图 3，表图混称（②） |
| lorenzo-valla | `Studi di grammatica italiana</em>,w 19` | `italiana</em>, 19` | OCR 残字（①） |
| lorenzo-valla | 三条书目缺句末句点（`Rinascimento</em>, 31: 155&ndash;181`、`Vivarium</em>, 44: 375&ndash;395`、`Cambridge, Mass., Harvard University Press`） | 各补 `.` | 句读（①） |
| leibniz-mind | `Searle, J., 1990. &ldquo;Minds, Brains, and Programs,&rdquo; … 3: 417&ndash;457` | `1980` | BBS 第 3 卷（1980）与正文 Searle 1980 相合，同页自相矛盾（②） |
| leibniz-mind | `Toronto University Press..` | `Toronto University Press.` | 双句点（①） |
| leibniz-mind | `&rdquo;<em>Pacific` / `&rdquo;<em>Journal` / `&rdquo;<em>Causation` / `&ldquo; Leibniz` | 补空格、去引号内前导空格 | 排版（①） |
| publichealth-ethics | notes.html `(Omerand et al. 2009; …)` | `(Omer et al. 2009; …)` | OCR 拼合（①）；不修则 omer-2009 引注静默丢失 |
| schlegel | `Lacoue-Labarthe and J.-L. Nancy, 1978` | `Lacoue-Labarthe, P., and J.-L. Nancy` | 缺第一作者名首字母（①） |
| schlegel | `deMan, P., 1996` | `de Man, P., 1996` | 姓氏分写（①） |
| cockburn | `Eigtheenth Century` / `Eurpoean Philosophy`（×2） | `Eighteenth` / `European` | 拼写（①） |
| cockburn | notes.html `grown son.In response` | `son. In response` | 缺空格（①） |
| conway | `Principia philosophiae antiquissimae ac recentissimae`（首见） | `… et recentissimae` | 同书前后两写，同页自相矛盾（②） |
| conway | `<em>apocotastasis</em>` | `<em>apokatastasis</em>` | 拼写（①） |
| conway | `<em>History of Philosophy Quarterly, </em>39(1):21&ndash;44.` | `<em>History of Philosophy Quarterly</em>, 39(1): 21&ndash;44.` | 标点入斜体、缺空格（①） |
| conway | `(by Loptson, Conway1998)` / `Mercer 2012 and 2019 ,` | `Conway 1998` / `2019,` | 缺空格、逗号前空格（①） |
| leibniz-ethics | `<em>Philospohical Papers and Letters,</em>` | `<em>Philosophical Papers and Letters</em>,` | 拼写与逗号入斜体（①） |
| locke-on-medicine | `M.D. Ranslated from` / `&ldquo;Vaccuum&rdquo;` | `Translated` / `Vacuum` | 拼写（①） |
| locke-on-medicine | `&ldquo;Eloge de feu Mr. Locke.&rdquo;,` / `12: 243&ndash;284,` | 去引号内句点、末逗号改句点 | 标点（①） |
| montesquieu | `Montesquieu and Rouseau` / `University of Michign Press` | `Rousseau` / `Michigan` | 拼写（①） |
| montesquieu | `31 (3): 469-499` | `31(3): 469–499` | 卷期空格与半字线（①） |
| montesquieu | hulliung-1976 条末缺句点 | 补 `.` | 句读（①） |
| modesty-humility | 7 条书目期刊名前缺逗号 | 补 `,` | 书目标点（①） |
| modesty-humility | `&ldquo;Aidws in Epictetus&rdquo;` / `&ldquo;&rsquo;A Monkish Virtue?&rsquo;` | `Aid&#333;s` / `&lsquo;…&rsquo;` | 希腊转写与引号方向（①） |
| modesty-humility | kelly-2010 `Disagreement` 缺斜体；aquinas-1981 链接后缺句点 | 补斜体、补句点 | 书目体例（①） |
| obligationes | `Breen-Pedersen &amp; Pinborg 1976` / `Uckelman, Maat and Rybalko 2018` | `Green-Pedersen` / `2008` | 与书目条目不符（②） |
| obligationes | `J. Pinbord` / `Rober Swyneshed` | `Pinborg` / `Robert` | 拼写（①） |
| obligationes | keffer-2001／read-2020／yrjönsuuri-2015 条末缺句点 | 补 `.` | 句读（①） |
| origin-descent | `Preservaton` / `Darwin1869` / `Williams and Noegate` / `thirrd` / `Ethics an Contemporary` / `[M.J.S.}` | `Preservation` / `Darwin 1869` / `Norgate` / `third` / `and` / `[M.J.S.]` | 拼写与括号（①） |
| origin-descent | darwin-1872 条 `[<a …>…</a></li>` 缺闭合 `]` | 补 `]` | 截断（①） |
| oakeshott | `Nichomachean`（两处） | `Nicomachean` | 拼写（①） |
| oakeshott | grant-2012 条末缺句点 | 补 `.` | 句读（①） |
| object | notes `VII 15.1939b20&ndash;25` / `XI 9.1058b80&ndash;12` | `1039b20–25` / `1058b8–12` | OCR 掉位与衍 0（①） |
| object | `Wien: &Ouml;bvetHpt` / `<em>Oxford</em>: Oxford` / `<em>Words without Objects:</em> ,` | `ÖBV & HPT` / `Oxford:` / `Words without Objects` | 出版社、斜体与标点（①） |
| occasionalism | `(Weinburg 1964, 272)` / `Bouillier 1865` | `Weinberg` / `1854` | 拼写与年份（①②） |
| occasionalism | `Trunbout: Brepols` / `Constructionsn` | `Turnhout` / `Constructions` | 拼写（①） |
| erasmus | `quiddities and ecceities` / `Duncker &amp; Humbolt` / `Dodds, Gregory , 2009` | `haecceities` / `Humboldt` / `Gregory,` | 拼写与空格（①） |
| erasmus | `&Eacute;<em>rasme…` / `<em>. Desiderius Erasmus…` | 斜体含重音字母、去首点 | 斜体错位（①） |
| albo-joseph | `R. Josepf Albo` / `Miscel&aacute;neade` / `Dragestellt` / `W. Schlessinger` | `Josef` / `Miscelánea de` / `Dargestellt` / `Schlesinger` | 拼写（①） |
| albo-joseph | `Joseph Albo&rsquo;s, <em>Buch Ikkarim` | 去逗号 | 标点（①） |
| epictetus | `G&#333;ttingen` / `Vandenh&#333;ck` / `Dictionaire` / `Reallexicon` | `Göttingen` / `Vandenhoeck` / `Dictionnaire` / `Reallexikon` | 实体与拼写（①） |
| epictetus | graver-2003 书名与刊名同裹斜体 | 分列斜体 | 斜体（①） |
| epictetus | `Cambridge :` / `Beyond :` | 去空格 | 排版（①） |
| epictetus | 重复的 Stadter 1980 条 | 删一 | 重复登记（②） |
| ethics-deontological | `Similansky` / `Sauders` / `Wedgewood` / `MacMahan` | `Smilansky` / `Saunders` / `Wedgwood` / `McMahan` | 拼写（①②） |
| blame | `doi: doi:10.3998` / `Wieland. (eds.)` / `in H, LaFollette` / `<em>…Philosophy&nbsp;</em>32` | 去重复前缀、正句点、正逗号、卷号出斜体 | 标点与斜体（①） |
| egoism | `Korsgaard, C, 2005` / `&ldquo;The Myth of Egoism,&rdquo;, in` | `C.` / 去多余逗号 | 缩写与标点（①） |
| emotion-Christian-tradition | 正文 `see Bash 2019)`，文献条作 2020 | `see Bash 2020)` | 同页自相矛盾（②） |
| emotion-Christian-tradition | 正文 `Richard S. Lazarus (1993)` 与 `(see 1993 p. 122)`，文献区只有 lazarus 1991 | 均改 1991 | 同页自相矛盾（②）；出处即 *Emotion and Adaptation* |
| emotion-Christian-tradition | `Doubleday: Garden City, New York.` | `Garden City, New York: Doubleday.` | 同页其余条目皆“地名: 出版者”（②） |
| emotion-Christian-tradition | `&ldquo;Startle&rdquo; <em> The Journal of Philosophy</em>` | `&ldquo;Startle,&rdquo; <em>The Journal of Philosophy</em>` | 篇名后缺逗号、em 内多空格（①） |
| emotion-Christian-tradition | `schlechthinig` | `schlechthinnig` | 德语 schlechthin＋-ig（①） |
| epistemology-language-tibetan | `Universit&agrave; degli Sudie di Napoli` | `Studi` | 意大利机构正名 Università degli Studi di Napoli（①） |
| epistemology-language-tibetan | `Oxford: Wiley Balckwell` | `Wiley Blackwell` | 出版者正名（①） |
| epistemology-language-tibetan | `<em>Etudes Asiatiques</em>` | `<em>&Eacute;tudes Asiatiques</em>` | 法语刊名缺重音（①） |
| arabic-islamic-mysticism | 正文 `With Sabziwārī's death in 1797 CE..` | `in 1873 CE.` | 同页作（1797–1873），1797 为生年；另去双句点（②①） |
| arabic-islamic-mysticism | `(Nicholson, IV: 1519&ndash;1516)` | `1516&ndash;1519` | 页码区间倒置（①） |
| arabic-islamic-mysticism | `Fuṣūṣ al-ḥakam`（伊本·阿拉比条） | `Fuṣūṣ al-ḥikam` | 同页另处作 ḥikam，标题正音（②） |
| arabic-islamic-mysticism | `Chittick, W. C., 2007. Ibn Arabī, <i>Ibn Arabī's Metaphysics of Imagination</i>` | 去重复的“Ibn Arabī,” | 作者名窜入题名（①） |
| arabic-islamic-mysticism | `Nasir Khusraw:The Ruby of Badakhshan` | 冒号后补空格 | 排印（①） |
| arabic-islamic-mysticism | `<i>Classical</i> <i>Persian Sufism…</i>` | 合为一处斜体 | 书名被切断（①） |
| arabic-islamic-mysticism | `Hunsburger`（正文两处与书目） | `Hunsberger` | 作者正名 Alice C. Hunsberger（①） |
| equal-ed-opportunity | `39(4): 137&ndash;1176`（doi 10.1257/jel.39.4.1137） | `1137&ndash;1176` | doi 自证起页（②③） |
| equal-ed-opportunity | `Social Epigentics and Equality of Opportunity` | `Social Epigenetics` | 拼写（①） |
| equal-ed-opportunity | `<em>Finnish lessons</em>` | `<em>Finnish Lessons</em>` | 书题大小写（①） |
| equal-ed-opportunity | `Russel Sage Foundation`（reardon-2011 条） | `Russell Sage` | 出版者正名，同页另一条即作 Russell（②） |
| equal-ed-opportunity | `Erica Weather,` | `Erica Weathers,` | 同页正文两处作 Weathers（②） |
| equal-ed-opportunity | `Institute for Higher Education, 1998` | `Institute for Higher Education Policy` | 同页正文作全名，机构正名（②） |
| emilie-du-chatelet | `(Original publication date: 1742.]` | `1742.)` | 括号不配对（①） |
| emilie-du-chatelet | `Studia Leibnitiana, 2(2):: 114–27` | `2(2): 114–27` | 双冒号（①） |
| emilie-du-chatelet | `Cirey dans la vie intellectualle`（两条） | `intellectuelle` | 法语拼写（①） |
| emilie-du-chatelet | `&ldquo;&ldquo;Sancti…nobis&rdquo;. Emilie` | 单引号起、`&rdquo;: Emilie` | 引号重复且题名内应为冒号（①②） |
| emilie-du-chatelet | `18ᵗʰ Century Persepctives` | `Perspectives` | 拼写（①） |
| emilie-du-chatelet | `Institut et Musee Voltaire` | `Mus&eacute;e` | 法语重音（①） |
| emilie-du-chatelet | `Istitut des textes et manuscrit modernes` | `Institut des textes et manuscrits modernes` | 机构正名（①） |
| emilie-du-chatelet | 正文 `Institutions physique`（1742 年版书名） | `Institutions physiques` | 同页书目作 physiques（②） |
| emilie-du-chatelet | `Lindberg and Robert S. Westman (ed.)` | `(eds.)` | 两编者（①） |
| emilie-du-chatelet | `Ruth Hagengruber (eds.)`（hutton 条） | `(ed.)` | 单编者（①） |
| emilie-du-chatelet | `Eileen O'Neill and Marcy Lascano (ed.)` | `(eds.)` | 两编者（①） |
| emilie-du-chatelet | `La physique expérimentale ver 1740` | `vers 1740` | 法语拼写（①） |
| emilie-du-chatelet | `systèmes et hypotheses` | `hypothèses` | 法语重音（①） |
| emilie-du-chatelet | `Hagengruber, Ruth, 2011` | `2012` | 正文与注 6、9、16 均引 2012，文集为 Springer 2012（②） |
| emilie-du-chatelet | `–––, 2011, “Between Newton and Leibniz…` | `2012` | 同上，正文引 Hutton 2012, 77–95（②） |
| gelukpa | `<em>The Great Treatise on the States of the Path…</em>` | `Stages of the Path` | 通行英译书名（《菩提道次第广论》）（①） |
| gelukpa | `lam byi gtso bo rnam gsum` | `lam gtso rnam gsum` | 威利转写多一词（《三主要道》）（①） |
| gelukpa | `<em>Tsongkhapa&rsquo;s</em> <em>Collected Works</em>` | 合为一处斜体 | 同页另两条书目未断（②） |
| emerson | `the Confucian <em>junxi</em>` | `junzi` | 儒家“君子”通行拼音（①） |
| emerson | `(Wirzrbicki, 95…` | `Wirzbicki` | 同页另处作 Wirzbicki（②） |
| emerson | `<em>Emerson&rsquo;s Antislavery Writings, </em>31` | `</em>, 31` | 逗号误入斜体、缺空格（①） |
| emerson | `<em>…Racial Anglo-Saxonism, </em>Cambridge` | `</em>, Cambridge` | 同上（①） |
| emerson | `<em>Individuality and Beyond: Nietzsche Reads Emerson, trans. Alexander Reynolds</em>` | 译者移出斜体 | 译者名误入书名斜体（①） |
| emerson | `<em>Handbook of American Romanticism,</em>` | `</em>,` | 逗号误入斜体（①） |
| emerson | `Clemens Spahr, Jan Stievermann (ed.)` | `(eds.)` | 三编者（①） |
| emerson | `Boston: A. Williams and Co., 1882)` | `A. Williams and Co.` | 年份重复、括号不配对（①） |
| antonio-rosmini | `another ten are deduced`（其后只列九条） | `another nine` | 同页自相矛盾（②） |
| antonio-rosmini | `Theodicy (theou dike)` | `theou dik&#275;` | 希腊语转写缺长音符（①） |
| film | `the entire <em>ouvre</em> of a director` | `oeuvre` | 拼写（①） |
| film | `Francois Truffaut` | `Fran&ccedil;ois` | 变音符缺失（①） |
| film | `N&ouml;ell Carroll`（Bordwell 条） | `N&ouml;el Carroll` | 同页他处作 Nöel（②） |
| film | `<em>Filmospohy</em>` | `Filmosophy` | 拼写（①） |
| film | `Krakauer, Siegfried` | `Kracauer` | 作者正名（①） |
| film | `Ranciere, Jacques` | `Ranci&egrave;re` | 变音符缺失（①） |
| film | Badiou 2013 `<em>Film Fables</em>, Cambridge: Polity` | `<em>Cinema</em>` | 同名书已属 Rancière 2006，Polity 2013 版 Badiou 书名为 Cinema（②） |
| film | `Grey M. Smith (eds.)`（plantinga-1999） | `Murray Smith` | 编者正名（①） |
| film | `Hugh Grey (tr.)`（bazin-1967） | `Hugh Gray` | 译者正名（①） |
| film | 正文 `Carroll and Choi 2006` | `2005` | 书目作 Carroll & Choi 2005（②） |
| sovereignty | `<strong>(</strong>124&ndash;125)` | `(124&ndash;125)` | 加粗残件（①） |
| sovereignty | `bombing of Iraq in December 1999` | `December 1998` | 同句并列科索沃 1999；“沙漠之狐”为 1998 年 12 月（②①） |
| sovereignty | `Thomas Pogge (1992, and 2008, 174&ndash;201)` | `(1992, 2008, …)` | 引证组多余逗号与 and（①） |
| sovereignty | `(Keohane &amp; Hoffman 1991)` | `Hoffmann` | 同页书目作 Hoffmann（②） |
| sovereignty | `Zone Books, 2010`（brown-2010 条目已标 2010） | 去尾年份 | 年份重复（①） |
| sovereignty | `Luther, Martin.,` | `Martin,` | 双标点（①） |
| sovereignty | `Machiavelli, Niccolo,` | `Niccol&ograve;` | 变音符缺失（①） |
| sovereignty | wilks-1964 缺句末句点 | 补句点 | 排印（①） |
| sovereignty | `2nd. edition`（pogge-2008） | `2nd edition` | 句点错位（①） |
| bohr-correspondence | hassoun-1989 `correspondence principle,”,` | 去多余逗号 | 双标点（①） |
| bohr-correspondence | `quantentheorische Umdeutung` | `quantentheoretische` | 德语正字（①） |
| auriol | friedman-1999 `C.A. Rietzel` | `C.A. Reitzel` | 出版者正名（①） |
| auriol | goris-2002 `Peter of Oriel` | `Peter of Auriol` | 人名正名（①） |
| auriol | `doi.org:10.1007/…`（martin-2026） | `doi:10.1007/…` | doi 前缀格式（①） |
| auriol | `The Stanford Encyclopedia Philosophy`（两条） | `…of Philosophy` | 缺 of（②） |
| auriol | pasnau-2008 `P. Kärkkäin` | `Kärkkäinen` | 编者正名（①） |
| moral-responsibility-empirical | 两个 `<h3>` 均编号 3.1（另一为 3.2） | 依次改 3.1／3.2／3.3 | 同页章节编号自相矛盾（②） |
| moral-responsibility-empirical | hofmann-2012 `102(6): 1318&ndash;133OB5` | `1318&ndash;1335` | OCR 混入大写字母，起止页自证（①） |
| moral-responsibility-empirical | sinnott-armstrong-2013 `<em>…Psychiatry</em>. pp. 851` | `</em>, pp. 851` | 句点误作逗号（①） |

## 四、2026-11-15 补登（分歧账建账时发现未登记件）

| slug | 原串 | 改正 | 依据 |
| ---- | ---- | ---- | ---- |
| bohr-correspondence | `&Uuml;ber quantentheorische Umdeutung` | `&Uuml;ber quantentheoretische Umdeutung` | 玻尔 1925 论文通行德语题名 quantentheoretische（①） |
| bohr-correspondence | `principle,&rdquo;,` 换行后 `<em>American Journal of Physics</em>` | `principle,&rdquo; <em>American Journal of Physics</em>` | 引号后重逗号删除并并行；同页他条均作 `,&rdquo; <em>`（①） |
| bodily-awareness | schwitzgebel-2007 `Schwitzgebel, Erica` | `Eric` | 作者正名（①） |
| bodily-awareness | alsmith-2015 `Sense ofOwnership` | `Sense of Ownership` | 缺空格（①） |
| bodily-awareness | barlassina-2019 `Luca.,` | `Luca,` | 双标点（①） |
| bodily-awareness | ehrsson-2022 题名缺收引号、`Nature Communication` | 补 `&rdquo;`；`Nature Communications` | 引号不配对、刊名误（①②） |
| bodily-awareness | gallagher-1986 `Aconceptual Clarification` | `A Conceptual Clarification` | 分词误合（①） |
| bodily-awareness | goldenberg-2003 `Goldsten and Gel&rsquo;s case` | `Goldstein and Gelb&rsquo;s case` | 人名正名（①） |
| bodily-awareness | kinsbourne-1995 `Attentionnal` | `Attentional` | 拼写（①） |
| bodily-awareness | lycan-2023 `Mroczko-WaSowicz` | `Mroczko-W&#261;sowicz` | 姓氏缺变音符（①） |
| bodily-awareness | martin-1993 `Naoimi Eilan, Rosaleen McCarty` | `Naomi Eilan, Rosaleen McCarthy` | 编者正名（①） |
| bodily-awareness | turvey-1995 `Carello, , 1995` | `Carello, 1995` | 多余逗号（①） |
| bodily-awareness | vignemont-2007 `One&lsquo;s Own Body` | `One&rsquo;s` | 左单引号误（①） |
| bodily-awareness | henri-1965 `Presses Universitaire de France` | `Universitaires` | 机构正名（①） |
| bodily-awareness | block-2005 `by Alva No&euml;&rdquo;:,` | `&rdquo;,` | 标点错乱（①） |
| bodily-awareness | o&rsquo;callaghan-2020 `University Press. 92&ndash;117` | `University Press, 92&ndash;117.` | 标点与句末（①） |
| bodily-awareness | clark-1997／melzack-1983／thelen-1994／gibson-1979 条末缺句点 | 补句点 | 排印（①） |
| bodily-awareness | shoemaker-1994 `Object Perception Model&rdquo;, 54(2)` | 去多余收引号 | 引号不配对（①） |
| bodily-awareness | matthen-2021 `The Dual Structure ofc touch` | `of Touch` | OCR 混入（①） |
| bodily-awareness | vignemont 条 `forthcoming` 而正文引 2021 | `2021` | 同页自相矛盾；文集 2021 年出版（②） |
| social-procedures | gale-1962 题名引号缺收尾、`L. Shapley, L.` 重复缩写 | 补 `&rdquo;`、去重 | 引号不配对（①） |
| social-procedures | meijering-2012 `2012,&ldquo;What` | 逗号后补空格 | 排印（①） |
| social-procedures | meijering-2014 题名收尾作 `&ldquo;` | `&rdquo;` | 引号方向误（①） |
| social-procedures | top-2018 `9(3),44;` | `9(3): 44.` | 卷期页码标点（①） |
| social-procedures | bulling-2015 `Strategic Abiliies` | `Abilities` | 拼写（①） |
| social-procedures | cechlérová-2005 `Cechl&eacute;rov&aacute;` | `Cechl&aacute;rov&aacute;` | 姓氏正拼（①） |
| bradley-moral | hegel-1807 `Bamberg und W&uuml;rzburg: Goebbardt` | `Goebhardt` | 出版者正名 J. A. Goebhardt（①） |
| bradley-moral | krook-1959 `Cambridge::` | `Cambridge:` | 双冒号（①） |
| bradley-moral | santayana-1933 `Santayana George, 1933` | `Santayana, George, 1933` | 姓与名未分隔（①） |
| bradley-moral | wollheim-1969 `fFirst published, 1959` | `First published, 1959` | 衍字（①） |
| bradley-moral | ethical-1951 `(Note: This volume omits Essays I, VI, VII.]` | `…VII.)` | 括号不配对（①） |
| bradley-moral | collected-1999 `Appearance ana Reality` / `Volume11:` | `and` / `Volume 11:` | 拼写与缺空格（①） |
| bradley-moral | ce-1901 `CE II.387&ndash;407 doi:` | 补句点 | 排印（①） |
| arabic-islamic-phil-math | `Avicenna (d. 937)` | `(d. 1037)` | 阿维森纳卒年（②①） |
| arabic-islamic-phil-math | `mutikallim&#363;n` | `mutakallim&#363;n` | 拼写（①） |
| arabic-islamic-phil-math | `Printing House of the Egyption Library` | `Egyptian` | 拼写（①） |
| arabic-islamic-phil-math | bertolacci-2006 `al-&Scaron;if&#257;&#417;` | `&#702;`（al-Šifāʾ） | 组合字符 OCR（①） |
| arabic-islamic-phil-math | gutas-2001 `in Wisnovsky 2001:, 1–38` | `2001: 1–38` | 冒号错位（①） |
| arabic-islamic-phil-math | kiankhah-2015 `Sophia Prennis` | `Sophia Perennis` | 刊名拼写（①） |
| arabic-islamic-phil-math | rashed-2015 `Al-Khwar&#299;zm&#299;` | `al-Khw&#257;rizm&#299;` | 转写正字（①） |
| arabic-islamic-phil-math | samaw’al-1972 `Université de Damascus` | `Université de Damas` | 机构正名（①） |
| arabic-islamic-phil-math | suhrawardī-1999 `(eds/)` | `(eds.)` | 残缺标点（①） |
| arabic-islamic-phil-math | berggren-2016 `Berggren, 2016` | `Berggren, J. L., 2016` | 缺名首字母（①） |
| arabic-islamic-phil-math | goodman-1992 条末缺句点 | 补句点 | 排印（①） |
| arabic-islamic-phil-math | `[Mph]`（两处）与 `[MPh]` | 统一 `[MPh]` | 同页缩写两体（②） |
| hutcheson | inquiry-1725 `[A] 1725 ,` | `[A] 1725,` | 逗号前空格（①） |
| hutcheson | adams-1976 `Motive Utilitarianism”:,` | `Motive Utilitarianism”,` | 题名后错标点（①） |
| hutcheson | arneson-2004 `Interpretated` | `Interpreted` | 拼写（①） |
| hutcheson | arneson-2004 `Defended”:,` | `Defended”,` | 题名后错标点（①） |
| hutcheson | kail-2001 `History of Philosophy Quarterly 18(1)` | 期刊名后补逗号 | 缺标点（①） |
| hutcheson | kivy-1976 `Burt Franklin and Co..` | `Co.` | 双句点（①） |
| hutcheson | clarke-1706 `excerpted as “ A Discourse` | `“A Discourse` | 引号内前导空格（①） |
| hutcheson | schmitter-2016 URL 末缺句点 | 补句点 | 缺标点（①） |
| hutcheson | 正文 `John Balguy… writes` ＋引块 | `writes:` | 引块前缺冒号（①） |
| hutcheson | 正文 `consists in ‘having … Affections.`（单引号且未收束） | 改双引号 `“…”` 并补收束 | 引号体例与未闭合（①） |
| hutcheson | smart-nd `19743`；正文 `Smart & Williams 1974` | `1973`（两处） | 年份误录、正文与书目矛盾（①②） |
| hutcheson | 正文 `not published until after Hutcheson’s death in 1755` | `not published until 1755, nine years after Hutcheson’s death` | 卒年与出版年相混（②；首段 1694–1746 自证） |
| ockham | guillelmi-1967 条 `Opera Theologica, 18 volumes` | `10 volumes` | 与列目自相矛盾（②；OTh 10 卷＋OPh 7 卷） |
| ockham | vol-nd-8 `Reportio` | `Reportatio` | 拼写（①） |
| ockham | epistola 条 `Friars Minor]);` | `Friars Minor];` | 多余反括号（①） |
| ockham | de-nd-2 `De election Caroli Quarti` | `De electione Caroli Quarti` | 拼写（①） |
| ockham | keele-2002 `Razor,</em>` | `Razor</em>,` | 逗号入斜体（①） |
| ockham | maurer-1978 `Nominalism:”` | `Nominalism”` | 题名内多余冒号（①） |
| ockham | spade-1999c `Ockhams’` | `Ockham’s` | 撇号错位（①） |
| kant-hume-morality | 两处 `doi:0.1093…` | `doi:10.1093…` | doi 缺前导 10（①） |
| kant-hume-morality | bricke-1996 题名末 `… Psychology John Bricke` | 删去窜入的作者名 | 作者名窜入题名（①） |
| kant-hume-morality | crisp-2019 `Benthem` | `Bentham` | 拼写（①） |
| kant-hume-morality | `F&ouml;ster` | `F&ouml;rster` | 拼写（①） |
| kant-hume-morality | radcliffe-2019 `Perspectives<em>,&rdquo; …Supplement</em>` | `Perspectives&rdquo;, <em>…Supplement</em>` | 斜体跨引号错位（①） |
| kant-hume-morality | robinson-2017 `2017 (eds.), 2017` | `(eds.), 2017` | 年份重复（①） |
| kant-hume-morality | `Suprenant`（5 处） | `Surprenant` | 拼写（①） |
| kant-hume-morality | [H]/[C]/[M]/[V] 说明段起 `(` 未闭 | 补 `)` | 括号未闭合（①） |
| kant-reason | møller-2020 `…in the</em> Critique of Pure Reason.` | `…in the Critique of Pure Reason</em>,` | 斜体提前收束（①） |
| kant-reason | rescher-2000 `Reach of Reason:</em> <em>Studies in…` | 合为一处斜体 | 题名被拆成两段斜体（①） |
| kant-reason | notes 注 35 `simply (?) as considerations` | `simply as considerations` | 作者遗留问号占位（①） |
| kant-social-political | o’neill-2016 `O’Neill, Onora 2016` | `Onora, 2016` | 缺逗号（①） |
| kant-social-political | waldron-1996 `Waldron, Jeremy 1996` | `Jeremy, 1996` | 缺逗号（①） |
| kant-social-political | yovel-1980 `Yovel, Yirmiyahu Yovel` | `Yirmiyahu` | 姓氏重复（①） |
| kant-social-political | stone-2018 `Kant: Constitutional Justice, and European Convention` | `Kant, Constitutional Justice, and the European Convention` | 双冒号且脱 the（①） |
| kant-social-political | willaschek-1997 `Jahrbuch für Recht und Ethik 5, 205–227` | 期刊名斜体、`5: 205–227` | 期刊名未斜体（①） |
| kant-social-political | fleischacker-1999 条末缺句点 | 补句点 | 缺标点（①） |
| kant-social-political | korsgaard-1997／wilson-1998 `, In …` | `, in …` | 句首 In 大写（①） |
| kant-social-political | doyle-1983 `205–235 and 323–353` | `205–235, 323–353` | 页码间英文 and（①） |
| knowledge-analysis | antognazza-2020 `120(3): 2020:277–308` | `120(3): 277–308` | 年份重复（①） |
| knowledge-analysis | hirvelä-2025 `59(2) :335–348` | `59(2): 335–348` | 冒号前空格（①） |
| knowledge-analysis | hirvelä-2025 `doi:10.111/nous.12516` | `10.1111/nous.12516` | doi 缺一位（①） |
| knowledge-analysis | cohen-1988 `1988 “How…` | `1988, “How…` | 年份后缺逗号（①） |
| knowledge-analysis | ichikawa 2017 条引号未闭合 `‘First’, in` | `‘First’”, in` | 引号未闭合（①） |
| knowledge-analysis | Jenkins 条 `2017,` | `2017-a,` | 正文引 2017-a 而条目无 a（②） |
| knowledge-analysis | gibbons-2013／ichikawa-2024 缺出版地 | 补 `Oxford:` | 缺出版地（①） |
| knowledge-analysis | pappas-2023 缺年份 | 补 `2023,` | 缺年份（①） |
| knowledge-analysis | worsnip-2017 `pp. 177-189` | `pp. 177&ndash;189` | 连字符应为连接号（①） |
| knowledge-value | carter-2020 `&ldquo; Epistemic Value…` | `&ldquo;Epistemic…` | 引号内前导空格（①） |
| knowledge-value | carter-2014 `Gordon, 2014 &ldquo;Objectual` | `2014, &ldquo;…` | 年份后缺逗号（①） |
| knowledge-value | jarczewski-2025 期刊名 `Episteme` 未斜体 | `<em>Episteme</em>` | 期刊名未斜体（①） |
| knowledge-value | goldman-1979 `*Justification and Knowledge* Boston: D. Reidel: 1–25` | `, Boston: D. Reidel, 1–25` | 标点错乱（①） |
| knowledge-value | derose-1992 `Research</em> , 52` | `</em>, 52` | 逗号前空格（①） |
| knowledge-value | pritchard-2010a `1-90` | `1&ndash;90` | 连字符应为连接号（①） |
| knowledge-value | pritchard-2011 条末缺句点 | 补句点 | 缺标点（①） |
| knowledge-value | turri-2016b 条末缺句点 | 补句点 | 缺标点（①） |
| knowledge-value | turri-2011a `URL = <[url](url)>` | `URL = <url>` | 嵌套方括号（①） |
| aristotle-causality | code-2015 `Theory and PRactice`／`Cambrdige` | `Practice`／`Cambridge` | 拼写（①） |
| aristotle-causality | witt-2015 `Phyiscs` | `Physics` | 拼写（①） |
| aristotle-causality | leunissen-2010-2 `Good Houskeeper.` | `Good Housekeeper.` | 拼写与句读（①） |
| aristotle-causality | bradie-1984 `Bradie, M., Miller, 1984, F. D.,` | `Bradie, M. and F. D. Miller, 1984,` | 姓名年份错位（①） |
| aristotle-causality | gaiser-1969 `4ᵗʰ Simposium` | `4th Symposium` | 上标字符与拼写（①） |
| aristotle-causality | sauvé-1992 `101, 791–825` | `101: 791–825` | 卷页缺冒号（①） |
| aristotle-causality | balme-1987／cooper-1987 `Issues in Aristotle Biology` | `Issues in Aristotle’s Biology` | 缺 ’s（①） |
| aristotle-causality | la-1976／gotthelf-1976 `1976/1977,“` | `1976/1977, “` | 逗号后缺空格（①） |
| aristotle-causality | wardy-1993 `1993,“` | `1993, “` | 逗号后缺空格（①） |
| aristotle-causality | boeri-1995 `Aristotle Physics` | `Aristotle’s Physics` | 缺 ’s（①） |
| aristotle-causality | henning-2009／stein-2011 `,”<em>` | `,” <em>` | 引号后缺空格（①） |
| aristotle-causality | stein-2021 条末缺句点 | 补句点 | 缺标点（①） |
| aristotle-causality | judson-2005 `Teleology,”,` | `Teleology,”` | 双标点（①） |
| aristotle-causality | furley-1999 `Aristotle’ Final Cause` | `Aristotle’s Final Cause` | 缺 s（①） |
| binarium | notes 引 Baur 拉丁文 `proporitionem` | `proportionem` | 拼写（①） |
| binarium | gilson-1955 `Institut supérieure de philosophie` | `supérieur` | 法语性数配误（①） |
| timon-phlius | decleva 2020 条 `Declava Caizzi` | `Decleva Caizzi` | 姓氏拼写（①） |
| truth-coherence | 正文 `(Candlish 2006)` | `(Candlish 2021)` | 正文年份与书目 2021 矛盾（②） |
| bergson | 正文 `Soulez & Worms 2002` | `Soulez et Worms 2002` | 同书两种写法（②） |
| bergson | 引文 `Avertissement … septième edition` | `édition` | 法文重音缺失（①） |
| olympiodorus | 正文 `Opsomer 2011`（书目为 2010） | `Opsomer 2010` | 年份与书目矛盾（②） |
| olympiodorus | opsomer-2010 `“Olymiodorus”` | `“Olympiodorus”` | 拼写（①） |
| olympiodorus | joosse-2021c `Twi New Translations` | `Two New Translations` | 拼写（①） |
| peirce-benjamin | 正文 `James Mills (1834–1906)`／`Benjamin Mills (1844–1870)`／`Herbert Henry Davis (1849–1916)` | 各补姓氏 `Peirce` | 三人为皮尔斯之子，脱姓（①②） |
| scholem | `Wohlfahrt, Irving`（正文与书目，2 处） | `Wohlfarth, Irving` | 学者姓氏拼写，Deutsche Biographie 作 Irving Wohlfarth（①） |
| scholem | ms 条 `New York: Schocken Books. Page numbers from the 1991 translation.` | 补出版年 `Schocken Books, 1991.` | 英译条缺出版年（①） |
| scholem | zadoff-2014 书名逗号误入斜体：`Das Leben des Werner Scholem,</em>`；译名条 `(trans.) Philadelphia: … Press 2018.` | 逗号移出斜体、补 `(trans.)` 后逗号与出版年逗号 | 体例（①） |
| environmental-aesthetics | lorenz-1950 `Studium Generale: Eitschrift` | `Zeitschrift` | 拼写（①） |
| environmental-aesthetics | erzen-2013 `Sassari: Edzione Edes` | `Sassari: Edizione EDES` | 出版者名拼写（①；官方版权页作 EDIZIONE EDES） |
| environmental-aesthetics | hepburn-1966 丛书括注置于篇名后 | 移至 *British Analytical Philosophy* 后 | 丛书信息位置（①） |
| environmental-aesthetics | hargrove-1979 篇名后缺逗号 | 补逗号 | 标点（①） |
| environmental-aesthetics | hettinger-2005 篇名末 `Environment:”`；loftis-2003 `Ethics”:` | 删多余冒号 | 标点（①） |
| environmental-aesthetics | orians-1986 空章号 `(ch. )` | 删除 | 占位残留（④） |
| environmental-aesthetics | ruskin-1846 `Smith, Elder&Co.` | `Smith, Elder & Co.` | 缺空格（①） |
| environmental-aesthetics | stecker-1999 `Amsterdam ; Atlanta`（窄空格＋分号） | `Amsterdam; Atlanta` | 标点（①） |
| environmental-aesthetics | gladden-obidzińska-2021 `special issue of … special volume 9` | `special volume 9 of *Contemporary Aesthetics*` | 语义重复（①） |
| environmental-aesthetics | zangwill-2005b `Revista di Estetica,</em>` | 逗号移出斜体 | 体例（①） |
| environmental-aesthetics | hill-2007 书目作 2007，正文引 Hill & Daniel 2008（21(1): 34–49 即 2008 年卷） | 书目改 2008 | 正文书目矛盾（②） |
| environmental-aesthetics | 正文 Hanich 2023，书目 hanich-2024（28(2), 2024） | 正文改 2024 | 正文书目矛盾（②） |
| bayes-theorem | 正文 `(Brinbaum 1962, 272)` | `(Birnbaum 1962, 272)` | 姓氏拼写（①） |
| bayes-theorem | 书目 `Sphon, W.`、注 1 `(Sphon, 1986)` | `Spohn` | 姓氏拼写（①） |
| bayes-theorem | 注 11 `(Halina 1988)` 以名代姓 | `(Mortimer 1988)` | 作者为 Halina Mortimer（②） |
| bayes-theorem | renyi-1955 `Scientiarium` | `Scientiarum` | 拼写（①） |
| bayes-theorem | bayes-1764 链接文字 `Fascimile` | `Facsimile` | 拼写（①） |
| bayes-theorem | hammond-1994 `Representations for of Probability` | `Representations of Probability` | 衍字（①） |
| bayes-theorem | 注 1 `probabilty` | `probability` | 拼写（①） |
| imprecise-probabilities | 正文 `要思想家` | `重要思想家`（缺字） | 缺字（①） |
| imprecise-probabilities | 11 条卷期页 `192:5 1527–1542` 式 | `192(5): 1527–1542` | 卷期与页码间缺冒号（①） |
| imprecise-probabilities | carr-2015 `2015 “Chancy…”`、`Topics 29 67–81` | 补逗号、`29: 67–81` | 标点（①） |
| imprecise-probabilities | ferson-1996 `Ginzburg,1996`、`54 133–144`；ferson-2004 `85 135–152` | 补空格与冒号 | 标点（①） |
| imprecise-probabilities | finetti-1964 书名重复、`Wiley. New York.` | 删重复、`New York: Wiley.` | 衍文与出版地倒置（①） |
| imprecise-probabilities | good-1983 书名重复、`University of Minnesota Press. Minnesota.` | 删重复、`Minneapolis: University of Minnesota Press.` | 衍文与出版地倒置（①） |
| imprecise-probabilities | hart-2015 `Hart. Casey`、`4 252–262` | `Hart, Casey`、`4: 252–262` | 标点（①） |
| imprecise-probabilities | miranda-2008 `Approcimate` | `Approximate` | 拼写（①） |
| imprecise-probabilities | williams-1976 `Przelęcki` | `Przełęcki` | 拼写（①） |
| imprecise-probabilities | wheeler-2011 `Malcom Forster`、`North-Holland. Amsterdam.` | `Malcolm`、`Amsterdam: North-Holland.` | 拼写与出版地倒置（①） |
| imprecise-probabilities | trautmann-2016 `Guijs van der Kuilen`、`2016 “Ambiguity…` | `Gijs van de Kuilen, 2016, “` | 拼写与标点（①） |
| imprecise-probabilities | ruggeri-2005 `25 623–667, Elsevier. Amsterdam` | `25: 623–667, Amsterdam: Elsevier.` | 标点与出版地倒置（①） |
| imprecise-probabilities | konek-nd `forthcoming “`、条末无句点 | 补逗号与句点 | 标点（①） |
| imprecise-probabilities | bradley-2016 `3:20`、bradley-2019／2016-2 条末无句点；voorhoeve-2016 `Stewart,2016` | 补冒号／句点／空格 | 标点（①） |
| buridan | `Dutihl Novaes, C.`（2 处） | `Dutilh Novaes` | 姓氏拼写（①） |
| buridan | normore-1985 `“Buridan’s Ontology,” ed. James Bogen, and James E. McGuire, <em>How Things Are…` | `in <em>How Things Are: …</em>, James Bogen and James E. McGuire (eds.),` | 编者结构与 in 缺失（②） |
| buridan | klima-2009 `Oxford-New York: Oxford.` | `Oxford-New York: Oxford University Press.` | 出版者残缺（①） |
| buridan | lines-2005 `Ethics</em>,”in` | `,” in` | 缺空格（①） |
| buridan | flüeler-1999 条末 `497–521` 无句点 | 补句点 | 标点（①） |
| buridan | thijssen-2001 两位编者作 `(ed.)` | `(eds.)` | 体例（①） |
| buridan | streijger-2010 `Aristotelis</em>,”,` 引号与斜体次序错乱 | `Aristotelis”</em>,` | 标点（①） |
| buridan | Klima/Sobol/Hartman/Zupko 2023 在 Modern 与 Translations 两区重复登记 | 删 Modern 区一条 | 重复条目（①） |
| xenocrates | Horky 2013 同文重复登记（一条引号错乱 `”Pythagorean“`） | 删畸形条，保留规范条 | 重复条目（①） |
| xenocrates | dörrie-1998 `philosophisce` | `philosophische` | 拼写（①） |
| xenocrates | garcía-2024 `<em>Themistius. Paraphrase of Aristotle</em>, De anima.` | 全题名入斜体 | 斜体断裂（①） |
| xenocrates | gutas-2010 `<em>Theophrastus</em> On First Principles (<em>known as his</em> Metaphysics)` | 全题名入斜体 | 斜体断裂（①） |
| xenocrates | raffa-2016 `<em>Claudio Tolemeo.</em> Armonica<em>. Con il…</em>` | 全题名入斜体 | 斜体断裂（①） |
| xenocrates | petrucci-2022 `“Platone. <em>Timeo</em>”. Introduzione` | `<em>Platone. Timeo</em>. Introduzione` | 斜体断裂（①） |
| xenocrates | calchi-2023 `Calchi, V,.`、`<em>The Theology of the</em> Epinomis` | `V.,`、整题名斜体 | 标点与斜体（①） |
| xenocrates | heinze-1892 `Stuttgart: Teubner, 1892` | `Stuttgart: Teubner` | 年份重复（①） |
| xenocrates | rashed-2004 `<em>&Alpha;rabic Sciences…` | `Arabic` | 希腊字母混入（①） |
| xenocrates | timotin-2012 `Brill: Leiden-Boston` | `Leiden-Boston: Brill` | 出版地倒置（①） |
| xenocrates | mansfeld-2020 `Runia, D, 2020` | `and D. Runia, 2020` | 标点（①） |
| xenocrates | 五条重复作者标记 `&ndash;&ndash; 20xx` | `&ndash;&ndash;&ndash;, 20xx` | 破折号缺一（①） |
| xenocrates | 正文 `Calchi 2020`（书目作 2023） | `Calchi 2023` | 正文书目矛盾（②） |
| holkot | 正文 `*Quod.*`／`*Quodl*.`／`*Quod*.` 三种缩写混用 | `*Quodl.*` | 同书缩写不一（①） |
| holkot | 正文 `f. f2ra` | `f. 2ra` | 衍字（①） |
| holkot | courtenay-1972 `Courtenay<em>, Covenant…` 逗号入斜体 | 逗号移出 | 体例（①） |
| holkot | hoffmann-1963 `Iher Ursprung` | `Ihr Ursprung` | 拼写（①） |
| holkot | keele-2007 `<em>Theological </em>quodlibeta<em> in the Middle Ages…` 斜体断裂、条末无句点 | 整题名斜体、补句点 | ① |
| holkot | kirjavainen-1990 `Congresss` | `Congress` | 拼写（①） |
| holkot | o’mara-1963（Part II，Chaucer Review 27(1)） | 1992（Part I 为 1992，卷次属 1992） | 年份倒置（②） |
| holkot | tachau-1987-2 `de Riijk` | `de Rijk` | 拼写（①） |
| holkot | grassi-1979 `71: 49-79` | `49&ndash;79` | 连接号（①） |
| holkot | tachau-1988 `geistesgeschichte` | `Geistesgeschichte` | 专名大小写（①） |
| representation-medieval | brower-2008 `117 (2): 1937&ndash;243` | `193&ndash;243` | 页码衍字（①） |
| representation-medieval | toivanen-2009 `Jyvaskyla`（2 处） | `Jyväskylä` | 变音符缺失（①） |
| representation-medieval | klima-2015 `New York: Fordham University.` | `Fordham University Press.` | 出版者残缺（①） |
| representation-medieval | panaccio-2017 `G.Klima (ed.)` | `G. Klima (ed.),` | 缺空格与逗号（①） |
| representation-medieval | tweedale-1990 `(ed.) <em>Historical` | `(ed.), <em>` | 缺逗号（①） |
| necessary-sufficient | 正文 `Downing1959` | `Downing 1959` | 缺空格（①） |
| necessary-sufficient | nebel-2019 `Nebel, Jacob 2019`、moore-2009 `Parker, Richard 2009` | 补逗号 | 体例（①） |
| necessary-sufficient | crupi-2020 `<em>Erkenntnis</em> 2020.` 年份重复 | `Erkenntnis.` | 衍字（①） |
| necessary-sufficient | gomes-2020 条 `<li>` 闭合写成 `-1/li>` | `</li>` | 标签破损（①） |
| necessary-sufficient | rothman-1976 `104:587&ndash;92 ` | `104: 587&ndash;92.` | 标点与空格（①） |
| necessary-sufficient | vanderweele-2017 `185, 11: 1041&ndash;1043` | `185(11): 1041&ndash;1043` | 卷期体例（①） |
| necessary-sufficient | 正文 `Nebel 2018`（书目 2019）、`von Fintel 1998`（书目 1997） | 改 2019／1997 | 正文书目矛盾（②） |
| cordemoy | `l’áction des corps`（正文与书目 2 处） | `l’action` | 重音误（①） |
| cordemoy | `l’Academie Français` | `l’Académie française` | 重音与性数（①） |
| cordemoy | `l’eclaircissement`、`lettre ecrite`（2 处）、`un cartesien` | 补 é | 重音缺失（①） |
| cordemoy | guerrini-1994 `Occasinalismo`、`filosophia` | `Occasionalismo`、`filosofia` | 拼写（①） |
| cordemoy | rosenfeld-1968 `Descartes to Le Mettre` | `La Mettrie` | 人名拼写（①） |
| cordemoy | nadler-2005 `“ Cordemoy…` | `“Cordemoy…` | 引号内多空格（①） |
| cordemoy | scheib-1997 `New York, Frankfurt am Main: P. Lang.` | `New York: P. Lang.` | 双出版地（①） |
| cordemoy | manning-2012 `12 (16); <a…` | `12(16). <a…` | 缺句点（①） |
| simon-faversham | donati-2003 `Aertsen zum 65</em>, Berlin/NY: Geburtstag` | `zum 65. Geburtstag</em>, Berlin/NY` | 书名与出版地拆散（①） |
| simon-faversham | ottaviano-1930 `Nazionale die Lincei` | `Nazionale dei Lincei` | 拼写（①） |
| simon-faversham | marmo-1995 `Sprachteorien in Spätantiken un Mittelalter`、`Geschichte der Sprachteorie` | `Sprachtheorien in Spätantike und Mittelalter`、`Sprachtheorie` | 拼写（①） |
| simon-faversham | pattin-1955 斜体断裂与 `België;` 分号 | 合并斜体、删分号 | 体例（①） |
| simon-faversham | vennebusch-1963 `des xiii.</em> <em>Jahrhunderts` 斜体断裂 | 合并 | 体例（①） |
| simon-faversham | tiné-1996 `…Middle Ages</em>. <em>Proceedings…` 斜体断裂 | 合并 | 体例（①） |
| simon-faversham | pinborg-1967 `Münster, Aschendorff.` | `Münster: Aschendorff.` | 体例（①） |
| simon-faversham | ebbesen-1986 `13<sup>th</sup>` 上标字符 | `13th` | 体例（①） |
| paradox-suspense | `more suspenseful on repeated to encounters` | `repeated encounters` | 衍字（①） |
| paradox-suspense | `<i>Touching the Void</i> (2004)` | `(2003)` | 上映年份误（②；影片 2003 年上映） |
| paradox-suspense | `<i>Michael Clayton</i> (2008)` | `(2007)` | 上映年份误（②；影片 2007 年上映） |
| paradox-suspense | gerrig-1997／smuts-2004 条末缺句点 | 补句点 | 标点（①） |
| paradox-suspense | mag-2011a／mag-2011b／smuts-2008 题名后缺逗号 | 补逗号 | 标点（①） |
| gersonides | perush-nd `Perush ‘al Sefer lyob` | `Iyob` | 拼写（①） |
| gersonides | sefer-1909 括号未闭合 `…Gerson Lange (Frankfurt am Main: Golde, 1909).` | 改 `…Gerson Lange. Frankfurt am Main: Golde, 1909).` | 括注错乱（①） |
| gersonides | goldstein-1992 篇名未加引号 `1992, Levi Ben Gerson’s Contributions…` | `1992, “Levi Ben Gerson’s Contributions to Astronomy”, in …` | 体例（①） |
| gersonides | green-2016 `Palgrave: MacMillan` | `Palgrave Macmillan` | 出版者体例（①） |
| gersonides | kellner-2010 `Boston, Academic Studies Press.` | `Boston: Academic Studies Press.` | 体例（①） |
| gersonides | klein-braslavy-1989 `<em>Da’ at</em>` | `Da’at` | 缺空格（①） |
| gersonides | husik-1916 `1916–1918,“Studies` | 补空格 | 标点（①） |
| gersonides | sirat-2003 `Les methodes`、touati-1973 `Les Editions` | 补 é／É | 重音缺失（①） |
| gersonides | glasner-2015 `Glasner, Ruth. 2015` | `Glasner, Ruth, 2015` | 标点（①） |
| gersonides | 正文 `(See North 1986, p. 25)`（书目仅 north-1989） | `North 1989` | 正文书目矛盾（②） |
| logic-fuzzy | běhounek-2014 编者名 `&#321;ukasiewicz, Thomas` | `Lukasiewicz, Thomas`（带 Ł 误置，编者为奥地利学者 Thomas Lukasiewicz） | 拼写（①） |
| logic-fuzzy | flaminio-2011 `Petr Hájek(eds.)`、hájek-2011 `Carles Noguera(eds.)` | 补空格 | 体例（①） |
| logic-fuzzy | hájek-2011 作者列 `Hájek, Petr, Franco Montagna, Carles Noguera` | 末作者前补 and | 体例（①） |
| logic-fuzzy | takeuti-1984 `Satako Titani` | `Satoko` | 拼写（①） |
| logic-fuzzy | nguyen-2005 缺出版地 | 补 `Boca Raton:` | 缺出版地（①） |
| logic-fuzzy | gödel-1932 `Anzeiger Akademie Der Wissenschaften Wien` | `Anzeiger der Akademie der Wissenschaften in Wien` | 期刊名体例（①） |
| logic-fuzzy | paris-2000 `(Studies in Fuzziness and Soft Computing. Volume 57)` | 逗号 | 标点（①） |
| logic-fuzzy | fermüller-2015 缺 `in` | 补 | 体例（①） |
| logic-fuzzy | zh 端 `[^supplementary-nd]`／`[^bibliography-nd]` 英文残句 | 改节首说明行“**补充文献：**” | ①④ |

## 五、2026-11-15 续批（zombies 回炉 s2.5 增项发现）

| slug | 原串 | 改正 | 依据 |
| ---- | ---- | ---- | ---- |
| zombies | 正文 `; compare Latham 2000, 72f.).` | `; compare Latham 2000, 72f.` | 段内括号计票 5 开 6 闭，句末 `)` 无对应开括号（编辑残迹）；Yablo／Chalmers 两括号各自闭合在案 |

## 六、2026-11-15 续批（xenophanes 回炉 s0 补课发现）

| slug | 原串 | 改正 | 依据 |
| ---- | ---- | ---- | ---- |
| xenophanes | 正文 B16 `Thracians that theirs are are blue-eyed and red-haired.` | `Thracians that theirs are blue-eyed and red-haired.` | 衍字（①）：引文句法只需一个 are（Ethiopians 分句同构），双写为编辑残迹；drift_scan unchanged 证明上游原文如此 |
| xenophanes | 正文 B14 `wear their own clothers and have a voice and body` | `wear their own clothes and have a voice and body` | 拼写（①）：clothers 非英语词，B14 通行译文为 clothes；drift_scan unchanged 证明上游原文如此 |

## 六、2026-11-15 续批二（zhu-xi s0 前置发现）

| slug | 原串 | 改正 | 依据 |
| ---- | ---- | ---- | ---- |
| zhu-xi | 正文 `and the *Mean* of the the nature endowed in humans by heaven` | 删一 `the` | 冠词重复（①）；句式为 Confucius…Mencius…and the *Mean* of the nature…平行结构，双 `the` 非法 |
| xenocrates | 研究文献节重复著录 `<li>Isnardi Parente, Margherita, 2012, <em>Senocrate-Ermodoro: Frammenti</em>, Naples: Bibliopolis, 1982 (includes an Italian translation of the fragments); new, revised edition, by T. Dorandi, Pisa: Edizioni della Normale.</li>` | 删除该 `<li>` | 结构错位（③）：同一文献（Frammenti 1982 初版＋2012 Dorandi 修订版）已在原始文献节两条分立著录，研究文献节再整条重复，上游编辑残迹；drift_scan unchanged 证明上游原文如此 |
| xenocrates | 正文 `see Aronadio-Tulli-Petrucci 2018 and Calchi 2020` | `…Calchi 2023` | 同页自相矛盾（②）：正文 2020 与书目唯一条目 Calchi, V., 2023（*The Theology of the Epinomis*, Routledge）冲突，引称无歧义指该书；015 轮已修书目行 punct/斜体，本轮补正文侧 |
| xenocrates | 正文 `Fleisher 2018, 175–176 = T 1 IP` | `Fleischer 2018` | 同页自相矛盾（②）：正文引称与书目唯一 2018 条目作者 Fleischer, K. J.（Philodem, Geschichte der Akademie, Brill 2018）拼写冲突；zh 照录侧同步改 |
| yorck | 书目 `Press, pp.23–69.` | `Press, pp. 23–69.` | 缺空格（①）：pp. 后缺半角空格，同页 15 处 pp. N 惯例形对照可核；drift_scan unchanged 证明上游原文如此 |

## 七、2026-11-16 续批三（zhu-xi r1 数字对账发现）

| slug | 原串 | 改正 | 依据 |
| ---- | ---- | ---- | ---- |
| zhu-xi | 正文 `Lü Zuqian (1134–1181)`（两处） | `Lü Zuqian (1137–1181)` | 生年排印手误（①）；吕祖谦学界通行生卒 1137–1181（钱穆《朱子新学案》、束景南《朱子年谱长编》通行年表），译文已按通行形 |

## 八、2026-11-16 回退战役与新发现（未应用，en/ 冻结后入表）

**回退**：一至七节全部条目于 2026-11-16 按 ADR-0062 回退至原始钉字节（分歧账 112 件 unregister→tombstone，英文镜像定点重转）——本节以下只记**回退后新发现**的缺陷与定性，均**不再改 en/**。

### 8.1 yorck（本轮复审发现，未应用）

| slug | 位置 | 上游原文 | 缺陷定性 | 参考读法 | 中文承载 | 凭证 |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| yorck | 书目 dilthey-1959 | `Stuttgart: B.G.Teubener.` | ① | B.G. Teubner | 照录区，无需译注 | 库内 `B.G. Teubner` 35 次 vs `Teubener` 1 次 |
| yorck | 书目 wartenburg-1866/1891 | `in Karfried Grün…der` | ① | Karlfried | 照录区，无需译注 | 库内 `Karlfried Gründer` 9 次 vs `Karfried` 2／`Karlfied` 1 |
| yorck | 书目 gründer-1965 | `Gr…der, Karlfied` | ① | Karlfried | 同上 | 同上 |
| yorck | 书目 gründer-1965 | `Entsehungsgeschichtliche` | ① | Entstehungsgeschichtliche | 同上 | 非德语词（Entstehung） |
| yorck | 书目 ×4 | `Vandenhoeck & Rupprecht` | ①/② | Vandenhoeck & Ruprecht | 同上 | 库内 112 次 vs 4 次；同页 `Van Den Hoeck` 亦错 |
| yorck | 书目 kaufmann-1928 | `Die Philsophie` | ① | Die Philosophie | 同上 | 非德语词 |
| yorck | 书目 kaufmann-1930 | `Geistegeschichte` | ① | Geistesgeschichte | 同上 | 库内 89 次 vs 1 次 |
| yorck | 书目 krakowski-1996 | `Krakowski, Jerezy` | ① | Jerzy | 同上 | 库内 `Jerzy` 40 次 vs 1 次 |
| yorck | 书目 krakowski-1996 | `Van Den Hoeck & Rupprecht` | ① | Vandenhoeck & Ruprecht | 同上 | 同页三条同社对照 |
| yorck | 书目 farin-2016 | `pp.23–69` | ①（排版空格） | pp. 23–69 | **纯排版，无需译注** | 同页 15 处 `pp. N` 惯例 |
| yorck | 书目 renthe-fink-1968 | `Renthe-Fink von, Leonhard` | **不改（命名选择）** | —— | —— | 2026-11-16 复审：贵族介词姓倒序属著录惯例，ADR-0062 决策 1 禁止改 |

### 8.2 本轮会话已应用后回退件（存档参照）

| slug | 位置 | 上游原文 | 缺陷定性 | 参考读法 | 中文承载 | 凭证 |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| xenophanes | 正文 B16 引文 | `Thracians that theirs are are blue-eyed` | ①（衍字） | 单 are | 第 2 节 B16 引文后译注 | 句法同构（Ethiopians 分句）；drift unchanged |
| xenophanes | 正文 B14 引文 | `wear their own clothers` | ①（非词） | clothes | 第 2 节 B14 引文后译注 | 非英语词；B14 通行译文 |
| xenocrates | 研究文献节 | 整条重复著录 Isnardi Parente 2012（与原始文献节两条分立重复） | ③ | 删 | 参考文献节译注 | 同页对照 |
| xenocrates | 正文 | `Calchi 2020` | ② | Calchi 2023 | 第 1 节相应句译注 | 书目唯一条目 2023 |
| xenocrates | 正文 | `Fleisher 2018` | ② | Fleischer 2018 | 第 1 节相应句译注 | 书目 Fleischer, K. J. |
| zhu-xi | 正文 | `the Mean of the the nature` | ①（叠字） | the nature | 相应节译注 | 平行句式 |
| zombies | 正文 | `Latham 2000, 72f.).` | ①（括号不配） | 去右括号 | 相应句译注 | 段内 5 开 6 闭 |
| zhu-xi | 正文 | `吕祖谦 1134` | ②（生年） | 1137 | 相应句译注 | 学界通行 1137–1181 |

### 8.3 复审待考（015 偿还线，回退后自动复原为上游形，登记备查）

| slug | 位置 | 上游原文 | 疑问 | 处置 |
| ---- | ---- | ---- | ---- | ---- |
| imprecise-probabilities | 书目 Trautmann 2016 | `Gijs van de Kuilen`（015 线曾改为 `Guijs van der Kuilen` 再改为 `Gijs van de`） | 荷兰学者通行拼法待核（van der / van de） | 回退保持上游形，待考 |
| organ-donation | 书目 | `Bioethics, 25(3)`（015 线曾改为 Cambridge Quarterly of Healthcare Ethics） | 期刊归属待核 | 回退保持上游形，待考 |
| film | 书目 Badiou 2013 | `Film Fables`（015 线曾改为 Cinema） | 题名与年份对应待核 | 回退保持上游形，待考 |
| simon-faversham | 书目 | `Spätantiken un Mittelalter`（015 线曾整条重构） | 重构依据待核 | 回退保持上游形，待考 |

## 九、2026-11-16 回退补录（015 偿还线 en 同改中未逐条入表者）

按 2026-11-16 裁定（ADR-0062 决策 5）：回退时逐件比对本地↔上游，文字变动补录本表、格式变动入补丁池，然后以上游 HTML 直接覆盖本地。本节补录 015 偿还线中仅记于分歧账 reason、未逐条入表的 12 件（其余各件见一至八节）。上游原文列即**现已复原的 en/ 字节**；中文承载列按第 4 条判定。

| slug | 位置 | 上游原文 | 缺陷定性 | 参考读法 | 中文承载 | 凭证 |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| alexander-crummell | 书目 Peterson 2011 题名 | `Untangliong` | ① | Untangling | 照录区，无需译注 | 015 偿还 cc6ba367f；2026-11-16 回退 |
| biology-philosophy | 书目（Proceedings 条、Richardson 条） | `Philosopy`；`Chicago Richardson` | ① | Philosophy；Richardson（删衍出出版地） | 照录区，无需译注 | 015 偿还 0e7bce3c7；回退 |
| bloch | 书目 Jay 1984 出版地；2013 条刊名 | `LA:`；`universitaies` | ① | CA:（Berkely 在加州；加州缩写型）；universitaires | 照录区，无需译注 | 015 偿还 ee5029df7；回退 |
| economic-democracy | 书目多条＋页码区间 | `Napthali`；`rsaelsson`；`Anaylse`；`Econonomy`；`469–406` | ①② | Naphtali；rsælsson；Analyse；Economy；406–469（区间倒置） | 照录区，无需译注 | 015 偿还 7c7c386f8；回退 |
| elisabeth-bohemia | 书目 1935 条、德文通信集条 | `corr spondence`（断字）；`Briefeschel` | ① | correspondance；Briefwechsel | 照录区，无需译注 | 015 偿还 99ad7a4e4；回退 |
| erfurt | 书目刊名 | `Historiagraphia`；`Mystic` | ① | Historiographia；Mystik | 照录区，无需译注 | 015 偿还 3b0483ecc 批量；回退 |
| lady-masham | 书目 1696 条、2003 条 | `Awsnsham`；`Philosopherspecial-character`（实体残迹） | ① | Awnsham；Philosophers | 照录区，无需译注 | 015 偿还 3b0483ecc 批量；回退 |
| lambert-auxerre | 书目 | `Bucker`（Buckner）；`Lit` | ① | Buckner；Litt | 照录区，无需译注 | 015 偿还 99ad7a4e4；回退 |
| landmann-kalischer | 书目四条 | `Nassar Nassar`（叠词）；`Peregini.`；`erforen`；`Wschefold` | ① | Nassar；Peregrini；erfroren；Schefold | 照录区，无需译注 | 015 偿还 99ad7a4e4；回退 |
| law-ideology | 书目 Steger 条 | `2007, Steger,`；`96, 2, March,`；`496`；衍 `s` | ① | 2007; Steger；96(2):；496. | 照录区，无需译注 | 015 偿还 99ad7a4e4；回退 |
| leibniz-evil | 书目 Schmaltz 条、正文页码 | `Schmalz`；`-45).`；`21(1):17` | ① | Schmaltz；45).；21(1): 17 | 相应句＋书目，译注队列 | 015 偿还 02aed01e7；回退 |
| spacetime-convensimul | 书目 Ohanian 条、题名 | `Ohanion`；`Simultaniety` | ① | Ohanian；Simultaneity | 照录区，无需译注 | 015 偿还 721e7e752；回退 |

**格式层（入补丁池）**：incommensurability（`Einstein1949b` 缺空格）、lakatos（`Lakatos1978a` 缺空格）、yorck（`pp.23–69` 缺空格）——三件本地与上游可见文字同，仅空格层差异，按第 2 条入补丁池目录正本 `baseline/en-patches/`（P-001~P-003，字段见 `INDEX.json`）。

**格式/文字分类审计**：112 件回退件逐件比对（`script/_rollback_classify.txt` 留存本地凭证）：格式 3、文字 109；文字件全部可在本表一至九节定位。

## 十、2026-11-18 B0 全库遍历新发现（specs/044 判定器，ADR-0072 决策 1）

**来源**：`specs/044-b0b1-baseline` 的 B0 十谓词对 1,872 词条全库遍历（`b0_scan_all.py`），通过 1,863 / 失败 9；判据修正（排除 `\[2ex]` align 间距、LaTeX 命令名识别、section 允许人名式 h2）后定性如下。8 件真实疏漏入表（文字层，en/ 冻结不改），1 件（questions）为判据歧义不入表。epistemic-game / goedel / logic-propositional 的定界符计数均配对，失败源为**花括号**：嵌套定界符或孤立花括号，逐条见凭证列。

| slug | 位置 | 上游原文 | 缺陷定性 | 参考读法 | 中文承载 | 凭证 |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| phil-bio-latin-america | 正文 §2 | `Kuhn (1962 [1970\)` | ① | `Kuhn (1962 [1970])`（右方括号误植为 LaTeX 闭定界符 `\)`） | 相应句，译注队列 | specs/044 试金石＋栈匹配：全文 `\)` 比 `\(` 多 1，孤立处唯一 |
| ramsey | 正文 §3 冗余真理论 | `\(a\) has \)(R\) to \(b\)` | ① | `\(a\) has \(R\) to \(b\)`（`\)` 误植于 "has" 与 "(R)" 之间，两处同型） | 相应句，译注队列 | 栈匹配孤立 `\)` ×2（同型错位）；同段对照 `\(a\) has \(R\)` 正确形 |
| discourse-representation-theory | §3.2 验证条件列表 | `\(g\)[K']h\)` | ① | `\(g\)[K']\(h\)`（`\)` 误植，应为闭 `\)` 后接 `\(h\)`；或 `\([K']h\)` 视上下文） | 相应句，译注队列 | 栈匹配孤立 `\)` ×1；上下文 `\(g\)[K']h\)` 与 `\(h\)` verifies 对照 |
| common-knowledge | §2 Figure 1.2 后首句 | `At each stage i\), the agent` | ① | `At each stage \(i\)`, the agent`（`\)` 误植，应为 `\(i\)`） | 相应句，译注队列 | 栈匹配孤立 `\)` ×1；`i\)` 前无对应 `\(` |
| typelogical-grammar | §2 范畴类型列表两处 | `\(<em>B</em> &otimes; <em>A</em>)`；`((np\s)/np)\(<em>np</em>\s\)` | ① | 定界符与 HTML `<em>` 标签交错错位：`\(` 后内容含未闭标签或反向——人审定为"`\(` 应在 `<em>` 之外"或"标签应移出公式" | 相应句，译注队列 | 栈匹配未配对 `\(` ×2；两处均为 `\(`+`<em>` 交错，MathJax 渲染必错 |
| epistemic-game | §2 多处（162 个公式） | `\text{ if, and only if, \(x\succeq_i y\)`；`\mbox{ \(i\)` | ① | `\(` 嵌套于 `\text{}`/`\mbox{}` 内——MathJax 不支持嵌套定界符，应为 `\text{if, and only if, }x\succeq_i y`（文本出 `text` 后再开公式） | 相应公式，译注队列 | 修正后判据逐公式扫描：162 个嵌套定界符公式；首例 `\text{...\(x\)` 净 depth=1 |
| goedel | §2 定理陈述 | `2^{\kappa\)`；`\(+}\)` | ① | `2^{\kappa}\)`（闭花括号误植为 `\)`）与孤立 `\(+}\)`（多 `}`）——两处花括号错位 | 相应公式，译注队列 | 修正后判据逐公式扫描：54 个；首例 `\(\kappa , 2^{\kappa\)` 净 depth=1、次例 `\(+}\)` depth<0 |
| logic-propositional | §3 自然演绎规则 | `\AxiomC{\(\rA\supset\rB\)` 等 | ① | `\(` 嵌套于 `\AxiomC{...}` 花括号内未闭合——应为 `\AxiomC{\(\rA\supset\rB\)}`（闭 `\)` 后补 `}`） | 相应规则图，译注队列 | 修正后判据逐公式扫描：274 个；首例 `\begin{prooftree} \AxiomC{\(\rA\supset\rB\)` 净 depth=1 |
| questions | §2 定义式 | `\(C\in X\)\(\{P\}\)` | —（判据歧义） | `\(` 为 LaTeX 换行命令 `\` + 字面 `(`（非定界符），MathJax 渲染为换行后接括号，**疑似合法** | 无需译注 | 全文 `\(`=324/`\)`=324 配对（简单计数）；`(?<!\)` 排除后差 1 源于该处 `\(` 的配对 `\)` 前为 `}`、无法对称排除；留待人审确认渲染 |

**本节小结**：8 件入表（①类，均 en/ 冻结照录、译文按参考读法承载）；questions 判据歧义不入表（渲染验证后人审裁定）。math_brace 三词条（epistemic-game/goedel/logic-propositional）定界符计数配对、失败源为花括号嵌套/错位，已按公式级扫描凭证定位。

## 十一、2026-11-22 生卒反查批（specs/013 人名表 × 原文逐条比对）

**来源**：人名表已有生卒者 3,826 行回 `en/` 逐条比对同名括注（`script/tmp/audit_dates_vs_en.py`，产物 `specs/013-person-attribution/results/date-audit-2026-11-22.tsv`，102 条分歧），逐条判读（判定台账 `date-audit-2026-11-22-verdicts.tsv`）。定性：真缺陷 13 处／12 人入表，全部为 ①排印手误（数字倒置、脱字、同句他人年份串位）；其余为公元前记号跨括号、书目页码与通信年份误配、文献题名原样、SEP 源内两存与学界异说。

| slug | 位置 | 上游原文 | 缺陷定性 | 参考读法 | 中文承载 | 凭证 |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| max-stirner | 正文（摘录句） | `Auguste Comte (1898–1857)` | ① | `1798–1857`（孔德生 1798-01-19；同库 comte 专条与 addams-jane 条均作 1798） | 中文件空白件，译注队列 | 库内多数形＋Britannica（2026-11-22） |
| natphil-ren | 正文（菲戈句） | `Azariah Figo (1579–1547)` | ① | `1579–1647`（卒 1647-02-06，1547 系 1647 倒误） | n/natphil-ren.md 相应句，句内译注（已落） | 联网 Wikipedia Azaria Piccio（2026-11-22） |
| gene | 正文（摩尔根句） | `Thomas Hunt Morgan (1856–1945)` | ① | `1866–1945`（生 1866-09-25） | 中文件空白件，译注队列 | 联网（2026-11-22） |
| femapproach-pragmatism | 正文（库珀句） | `Anna Julia Cooper (1858–1954)` | ① | `1858–1964`（卒 1964-02-27；同库 anna-julia-cooper 条作 1858–1964） | 中文件空白件，译注队列 | 库内多数形（2026-11-22） |
| occasionalism | 正文 §1.3 与后文两处 | `Johannes Clauberg (1622–1655)` | ① | `1622–1665`（卒 1665-09-20；同库 clauberg 专条作 1622–65） | o/occasionalism.md 两处已改，后一处句内译注（已落） | 库内专条对照（2026-11-22） |
| federalism | 正文（普芬道夫句） | `Samuel Pufendorf (1632–1684)` | ① | `1632–1694`（卒 1694-10-13，1684 系 1694 倒误） | 中文件空白件，译注队列 | 联网（2026-11-22） |
| 18thGerman-preKant | 正文（弗兰克句） | `August Hermann Francke (1663–1723)` | ① | `1663–1727`（卒 1727-06-08） | 1/18thGerman-preKant.md 相应句，句内译注（已落） | GND 118534688（2026-11-22） |
| wolff-christian | 正文（同串） | `August Hermann Francke (1663–1723)` | ① | `1663–1727` | 中文件空白件，译注队列 | 同上（2026-11-22） |
| semiotics-medieval | 正文（阿伊句） | `Peter of Ailly (1330–1421)` | ① | `1350/51–1420`（卒 1420-08-09；1330 系脱字，1421 为少数说） | 中文件空白件，译注队列 | Wikipedia＋DSB（2026-11-22） |
| scientific-method | 正文（阿尔加罗蒂句） | `Francesco Algarotti (1721–1764)` | ① | `1712–1764`（生 1712-12-11，1721 系 1712 倒置） | 中文件空白件，译注队列 | GND 119086395（2026-11-22） |
| nicole-oresme | 正文（格雷欣句） | `Thomas Gresham (1519–1597)` | ① | `1519–1579`（卒 1579-11-21，1597 系 1579 倒置） | n/nicole-oresme.md 相应句，句内译注（已落） | 联网（2026-11-22） |
| latin-american-philosophy | 正文（傅立叶句） | `Charles Fourier (1772–1873)` | ① | `1772–1837`（卒 1837-10-10） | 中文件空白件，译注队列 | GND 118534572（2026-11-22） |
| kokugaku-school | 正文 §4.3（松平句） | `Matsudaira Yoshitatsu (1824–83)` | ① | 名从美浓高须藩第十代藩主松平义建，生卒 `1800–1862`（Wikidata Q11530568：1800-01-07／1862-09-13）；1824–1883 属其子德川庆胜，上游沿袭 Walthall 1998 之误 | k/kokugaku-school.md 相应句，句内译注＋译名订正（已落） | 联网 Wikidata／ja 维基／名古屋市书道美术馆页（2026-11-22） |

**不入表判定（留此备考）**：`Caterus (1597–1641)` 见 suarez 书目书名、`Alberico Gentili (1522–1608)` 见 bodin 论文题名——均系被引文献题名原样，非 SEP 文字缺陷；`Martin Buber (1878–1956)` 为 Łukasiewicz 生卒误配（同名邻近）；Dong Zhongshu、Candrakīrti、Nāgārjuna、Dietrich of Freiberg、Amo 属 SEP 源内两存（人名表依据列已注）；Figo/Morgan 等 12 处的表内值经核对本就正确，故本批只动勘误表与在途译文，不动人名表数值。

**本节小结**：13 件入表（①类，en/ 冻结照录、译文按参考读法承载）；其中 5 件中文承载已落地（natphil-ren、occasionalism、nicole-oresme、18thGerman-preKant、kokugaku-school，均在 s2.4_termchecked 在途件），其余 8 件挂译注队列，待相应词条重译或回炉时落地。

## 十二、2026-11-25 阶段 1.2 复核新发现（specs/062；格式层入补丁池）

上游 2026-11-23 对 `aristotle-psychology` 作正式修订时新引入一处双点错链，旧版（23935892e~1）无此串。属标记层（href 目标）缺陷，按 ADR-0062 第 2 条入补丁池（P-004），`en/` 本体零改动。

| slug | 位置 | 上游原文 | 缺陷定性 | 参考读法 | 中文承载 | 凭证 |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| aristotle-psychology | notes.html `note-1` 回链 | `<a href="index..html#ref-1">1.</a>` | ③（链接目标多一个点号） | `<a href="index.html#ref-1">1.</a>`（同页脚注回链） | 转换层补丁 P-004 修正；译文无影响（页内链接不落 md） | `git apply --check` 通过、`en_integrity --all` 缺件消失（2026-11-25）；上游 2026-11-25 修订已修正该错链，P-004 于 2026-12-09 退役 |

2026-12-09 上游同步：新 `html/aristotle-psychology/notes.html` 已是 `index.html`，P-004 命中 0；按补丁池程序删正本并重生成 INDEX，本条转为“上游已修”记录。
| augustine | 书目 Translations 节内 `<li>\n\n<h4>Spanish</h4> </li>`（2792 行） | ③（节标题误嵌在空列表项里，破坏 English/French/German/Italian 四节同构） | 节标题应在 `</ul>` 之后与兄弟节同级（`<h4>Spanish</h4>` 顶格） | 转换层补丁 P-005 修正（格式层；en/ 冻结照录）；无需译注 | 2026-11-25 B3.2 缺口探针文字流定位＋同节四节同构比对（`gap-probe-postbatch.json`）；2026-11-26 P-005 命中 1、账与转换同视图后 B3.2 gap→pool；2026-12-30 上游去空格（`<h4>Spanish</h4></li>`，2794 行），P-005 find 行随迁、expect 仍 1 |

## 十三、2026-11-27 组 A T130 新发现（habermas；用户批准入表）

**来源**：`specs/064-flow-spec-audit/results/e2e-habermas.md` §T130 人工定性（2026-11-27）；`en_source_audit` warn 5 逐条定性后，用户 2026-11-27“全部批准”入表。`html/` 冻结不改，`en/h/habermas.md` 忠实照录；中文承载待该件重译时落地。

| slug | 位置 | 上游原文 | 缺陷定性 | 参考读法 | 中文承载 | 凭证 |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| habermas | Bibliography › Works by Habermas（#WorkHabe，HTML L4199–4201）› 2012 [2017]《Nachmetaphysisches Denken II》条子项 chapter 3 | `des Ritus”,, translated as` | ①（排印手误：双逗号） | `des Ritus”, translated as`（单逗号） | 照录区，无需译注（参考文献条目照录；中文正文不复制） | HTML L4199–4201 同页姊妹条 chapter 4（L4203–4205，单逗号）、chapter 6（L4208–4209，无逗号）；`yuanwen/h/habermas.md` L823 照录；用户 2026-11-27 批准 |
| habermas | Bibliography › Works by Habermas › 2008b 条子项 chapter 9（HTML L4179–4181） | `Theory on Empitical Research` | ①（拼写：Empitical→Empirical） | `Theory on Empirical Research` | 照录区，无需译注（参考文献条目照录；中文正文不复制） | HTML L4179–4181；`en_source_audit` 未检出（拼写类不在其范围）；用户 2026-11-27 批准另立条目 |

## 十四、2026-11-27 T146 logic-preference 新发现

**来源**：`specs/064-flow-spec-audit/results/t145-tr03.md` §5；`html/` 冻结不改，`en/l/logic-preference.md` 忠实照录；中文按正确读法呈现并加译者注释。

| slug | 位置 | 上游原文 | 缺陷定性 | 参考读法 | 中文承载 | 凭证 |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| logic-preference | §6.1 “严格子关系”条（HTML L1910；en L540） | `\trianglerighteq_{\Gamma}` | ②（同页自相矛盾：弱关系符号用于严格子关系） | `\vartriangleright_{\Gamma}` | 译者注释②（§6.1 条目内锚点） | 同段下一行真值条件 HTML L1930／en L545 用 `\vartriangleright_{\Gamma}`；且定义式 `w\succ v` 为严格关系（2026-11-27 复核） |

## 十五、2026-11-27 T211 imprecise-probabilities 新发现

**来源**：`specs/064-flow-spec-audit/results/t211-review.md`；`html/` 冻结不改，`en/i/imprecise-probabilities.md` 忠实照录；中文按正确读法呈现并加译者注释。

| slug | 位置 | 上游原文 | 缺陷定性 | 参考读法 | 中文承载 | 凭证 |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| imprecise-probabilities | §2.3 首段（HTML “C.S. Pierce”；en L138） | `C.S. Pierce` | ①排印手误 | `C.S. Peirce`（皮尔士） | 译者注释①（§2.3 首段句末锚点） | 同段上下文列举 Keynes、Carnap、Popper，所指为 C.S. Peirce；HTML 全文 `Peirce` 0 次、`Pierce` 1 次（2026-11-27 核对） |
| imprecise-probabilities | §2.3 Keynes 引块（HTML “saying than an accession”；en L140） | `saying than an accession` | ①排印手误 | `saying that an accession` | 译者注释②（引块句末锚点） | 固定搭配 say that；HTML 全文 `than an accession` 仅此 1 次（2026-11-27 核对） |

## 十六、2026-11-27 T215 action 新发现（纯排版空隙类）

**来源**：`specs/064-flow-spec-audit/results/t215-review.md`；`html/` 冻结不改，`en/a/action.md` 忠实照录。按本表卷首口径，纯排版空隙类只入表、不强求译注。

| slug | 位置 | 上游原文 | 缺陷定性 | 参考读法 | 中文承载 | 凭证 |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| action | §5.1（en L188） | `pp.4–5` | ①纯排版空隙 | `pp. 4–5` | 纯排版，无需译注 | 同页他处均作 `pp. `（2026-11-27 核对） |
| action | §5.1（en L236） | `pp.134–7` | ①纯排版空隙 | `pp. 134–7` | 纯排版，无需译注 | 同上 |
| action | §5.4（en L346） | `pp.38–49` | ①纯排版空隙 | `pp. 38–49` | 纯排版，无需译注 | 同上 |
| action | §5.4（en L350） | `pp.111–117` | ①纯排版空隙 | `pp. 111–117` | 纯排版，无需译注 | 同上 |
| action | 文献 anscombe-1957（en L499） | `2000..` | ①纯排版重复句点 | `2000.` | 纯排版，无需译注 | 条目末重复句点（2026-11-27 核对） |
| action | 文献 searle-1983（en L967） | `Press..` | ①纯排版重复句点 | `Press.` | 纯排版，无需译注 | 条目末重复句点（2026-11-27 核对） |
| action | 文献 segvic-2011（en L971） | `pp.144–71` | ①纯排版空隙 | `pp. 144–71` | 纯排版，无需译注 | 同上 |

## 十七、2026-11-27 T218 action 一校新发现

**来源**：`specs/064-flow-spec-audit/results/t218-tr03.md`；`html/` 冻结不改，`en/a/action.md` 忠实照录。纯排版者只入表；`Harman 198;1997` 影响引用可溯，中文加译者注释（2026-11-29 复核后现编号②，§1 另增 action potentials 注①）。

| slug | 位置 | 上游原文 | 缺陷定性 | 参考读法 | 中文承载 | 凭证 |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| action | §1 第 3 段（en L18） | `Mele. 2010` | ①排印手误 | `Mele 2010` | 纯排版，无需译注 | 同段他处均作 `Mele 2010`（2026-11-27 核对） |
| action | 脚注 note-2（en L475） | `a primary reason the explains the action` | ①排印手误 | `a primary reason that explains the action` | 纯排版，无需译注 | 关系代词误作定冠词；中文译文不涉此形（2026-11-27 核对） |
| action | 脚注 davidson-1970b（en L188） | `P*hilosophy of History and Action*` | 格式（斜体标记错位） | `*Philosophy of History and Action*` | 纯排版，无需译注 | 书名首字母落在斜体外（2026-11-27 核对） |
| action | §4.4（en L162） | `Harman 198;1997` | ①排印手误（年份） | `Harman 1986; 1997` | 译者注释②（§4.4 首句句末锚点） | 同篇 §4.5 作 `Harman 1986; 1997`（2026-11-27 核对） |
| action | §5.3（en L328） | `Prichard 1945:` | ①纯排版标点 | `Prichard 1945;` | 纯排版，无需译注 | 同处引注并列用分号（2026-11-27 核对） |
| action | §5.3（en L328） | `paralized` | ①排印手误 | `paralyzed` | 纯排版，无需译注 | 中文作“瘫痪”，不涉英文拼写（2026-11-27 核对） |
| action | §5.3（en L336） | `pursued.The` | ①纯排版空隙 | `pursued. The` | 纯排版，无需译注 | 句号后缺空格（2026-11-27 核对） |
| action | §8（en L436） | `Santos 2020;)` | ①纯排版标点 | `Santos 2020)` | 纯排版，无需译注 | 括注内多余分号（2026-11-27 核对） |

## 十八、2026-11-27 T223 axiom-choice 新发现

**来源**：`specs/064-flow-spec-audit/results/t223-review.md`；`html/` 冻结不改，`en/a/axiom-choice.md` 忠实照录。

| slug | 位置 | 上游原文 | 缺陷定性 | 参考读法 | 中文承载 | 凭证 |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| axiom-choice | §2 第 4 段（en L86） | `$\{a_{1}, \ldots, a_{n}, b_{1},\ldots,b_{n}\} with each pair \{a_{i}, b_{i}\} \in P$.` | 格式（公式定界符错位：英文短语被包入数学） | `$\{a_{1}, \ldots, a_{n}, b_{1},\ldots,b_{n}\}$ with each pair $\{a_{i}, b_{i}\} \in P$` | 译文按正确读法拆为两个公式（纯排版，无需译注） | 英文短语 “with each pair” 不应在数学模式内；拆后语义完整（2026-11-27 核对） |
| axiom-choice | §5（en L243） | `^{,}` | 格式（游离上标逗号） | 删除 | 译文略去（纯排版，无需译注） | HTML 该处仅有游离 `^{,}`，无对应文字（2026-11-27 核对） |
| axiom-choice | §3（en L108） | `for all $i\in J$` | ①符号／排印（J 未定义） | `i\in \operatorname{dom}(f)` | 译文照录，不加译注 | 上下文定义域为 $I$ 的子集（2026-11-27 核对） |
| axiom-choice | §3（en L110） | `for any $x$, $y\in P$` | ①符号（链定义应为 $C$） | `for any $x$, $y\in C$` | 译文照录，不加译注 | 链 $C$ 是 $P$ 的子集（2026-11-27 核对） |
| axiom-choice | §3（en L122） | `S_{i_1},\ldots, S_{i_k}` | ①符号（末项应为 $i_n$） | `S_{i_1},\ldots, S_{i_n}` | 译文按参考读法改正 | 前文列举 $n$ 项（2026-11-27 核对） |
| axiom-choice | §4（en L183） | `Sikorski 1949`／书目 `sikorski-1948` | ①年份不一致 | 1949／1948 待考 | 译者注释②（§4 该句句末锚点） | 正文 1949、书目 1948（2026-11-27 核对） |
| axiom-choice | §5（en L257） | `\{((x,0),(x,1) : x\in A\} \cup \{((x,1),(x,0)\} : x\in A` | ①格式／符号（括号残缺、x∈A 应为 x∈U） | `\{((x,0),(x,1)) : x\in U\} \cup \{((x,1),(x,0)) : x\in U\}` | 译者注释④（§5 该句句末锚点） | 按 U 粘合两份 A 的等价关系；x∈A 会使 R 过度合并（2026-11-27 核对） |

## 十九、2026-11-27 T229 newton-principia 新发现

**来源**：`specs/064-flow-spec-audit/results/t229-review.md`；`html/` 冻结不改，`en/n/newton-principia.md` 忠实照录。纯排版者只入表、不强求译注。

| slug | 位置 | 上游原文 | 缺陷定性 | 参考读法 | 中文承载 | 凭证 |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| newton-principia | 文献 smith-2002（en L522） | `pp. 31-70..` | ①纯排版重复句点 | `pp. 31-70.` | 纯排版，无需译注 | 条目末重复句点（2026-11-27 核对） |
| newton-principia | §2（en L36） | `guest it to be Elliptical` | ①排印手误 | `guessed it to be Elliptical` | 纯排版，无需译注 | 上下文为 guess 的过去式（2026-11-27 核对） |
| newton-principia | 脚注 note-3（en L350） | `maris nostril` | ①排印手误（拉丁文） | `maris nostri` | 纯排版，无需译注 | 拉丁文所有格应为 nostri（2026-11-27 核对） |
| newton-principia | 脚注 note-9（en L362） | `Rudolphime Tables` | ①排印手误 | `Rudolphine Tables` | 纯排版，无需译注 | 同条他处作 Rudolphine（2026-11-27 核对） |
| newton-principia | 脚注 note-26（en L396） | `35, 2986` | ①排印手误（年份） | `35, 1986` | 纯排版，无需译注 | 上下文为 1986 年卷期（2026-11-27 核对） |

## 二十、2026-11-27 T235 logic-dynamic 新发现

**来源**：`specs/064-flow-spec-audit/results/t235-review.md`；`html/` 冻结不改，`en/l/logic-dynamic.md` 忠实照录。纯排版／语法者只入表。

| slug | 位置 | 上游原文 | 缺陷定性 | 参考读法 | 中文承载 | 凭证 |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| logic-dynamic | §4.3（en L364） | `and proved that` | ①语法／排印（缺主语） | `and they proved that` | 中文译“并证明了”，语义自足，无需译注 | 第二处 and 后缺主语（2026-11-27 核对） |
| logic-dynamic | §3.3（en L326） | `\{x: $` | 格式（行内定界符内侧空白） | `\{x:$` | 译文按格式规范去除空白，无需译注 | 行内公式闭合前多一空格（2026-11-28 核对） |
| logic-dynamic | §2.1（en L68） | `V((A\lor B) = V(A) \cup V(B)` | ①排印／手误（括号误植：多一左括号、缺一右括号） | `V(A\lor B) = V(A) \cup V(B)` | 译文按参考读法更正，无需译注 | 2026-11-28 一校核对 |

## 二十一、2026-11-28 T249 japanese-aesthetics 新发现

**来源**：`specs/064-flow-spec-audit/results/t249-tr03.md`；`html/` 冻结不改，`en/j/japanese-aesthetics.md` 忠实照录。纯排版／语法者只入表。

| slug | 位置 | 上游原文 | 缺陷定性 | 参考读法 | 中文承载 | 凭证 |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| japanese-aesthetics | Acknowledgments | `the films discussed in Section 7` | ②同页自相矛盾（影片实见 §10） | `the films discussed in Section 10` | 译文作“第 10 节”，译者注释② | 2026-11-28 一校核对 |
| japanese-aesthetics | §3（侘） | `See section 7, below, on cutting` | ②同页自相矛盾（“切”的专节实为 §9） | `See section 9, below, on cutting` | 译文作“第 9 节”，译者注释① | 2026-11-28 sg-01 核对 |

## 二十二、2026-11-28 T252 kokugaku-school 新发现

**来源**：`specs/064-flow-spec-audit/results/t252-review.md`；`html/` 冻结不改，`en/k/kokugaku-school.md` 忠实照录。纯排版／语法者只入表。

| slug | 位置 | 上游原文 | 缺陷定性 | 参考读法 | 中文承载 | 凭证 |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| kokugaku-school | §2.2 节题（en L36） | `Kada no Azumamaro (1666–1736)` | ①年份手误（同篇 §1 导论作 `1669–1736`） | `1669–1736`（生 1669-02-03） | 译文节题作 1669–1736，译者注释① | 国学院大学 digital museum（2026-11-28 查）＋dbpedia 生卒 |
| kokugaku-school | §3.1 引文（en L62） | `[and no sooner were these theories introduced … than tremendous chaos erupted.` | ①排印（方括号未闭合） | 去掉未配对的 `[`，引文语义不变 | 译文按参考读法，无需译注 | 括号计数：开 1／闭 0（2026-11-28） |
| kokugaku-school | §3.2 两处引文（en L86、L92） | `(Kuzubana {1968–1975: 8: 147]`；`… 8: 160]` | ①排印（花括号起、方括号收） | `(Kuzubana 1968–1975: 8: 147)`；`(Kuzubana 1968–1975: 8: 160)` | 译文按参考读法，无需译注 | 两处均 `{` 起 `]` 收（2026-11-28） |

## 二十三、2026-11-28 T261 digital-art 新发现

**来源**：`specs/064-flow-spec-audit/results/t261-review.md`；`html/` 冻结不改，`en/d/digital-art.md` 忠实照录。纯排版／语法者只入表。

| slug | 位置 | 上游原文 | 缺陷定性 | 参考读法 | 中文承载 | 凭证 |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| digital-art | 导论（en L8） | `we can expect to to learn` | ①排印（重复 `to`） | `we can expect to learn` | 纯排版，无需译注 | 2026-11-28 核对 html 原串 |
| digital-art | 书目 Ackermann 条（en L224） | `Andreas Rauscher, Andreas and Daniel Stein` | ①排印（重复名 `Andreas`） | `Andreas Rauscher, and Daniel Stein` | 句内译注（Sicart 引文后） | 2026-11-28 核对 html 原串 |
| digital-art | 书目 Ackermann 条（en L224） | `pp.7-23` | ①排印（缺空格、连接号） | `pp. 7–23` | 纯排版，无需译注 | 2026-11-28 核对 html 原串 |
| digital-art | 书目 Ackermann 条（en L224） | `Medien-und Kulturwissenschaften` | ①排印（德语并列复合缺空格） | `Medien- und Kulturwissenschaften` | 纯排版，无需译注 | 2026-11-28 核对 html 原串 |
| digital-art | §4.3（en L157） | `Paul & Kaufman, eds., 2014)` 后缺句号 | ①排印（句末标点缺失） | `…2014).` | 纯排版，无需译注 | 2026-11-28 T266 核对 html 原串 |

## 二十四、2026-11-29 064 pilot 两轮移交 en 候选处置

**来源**：`specs/064-flow-spec-audit/results/pilot/sg01-*.md` §4／§5（sg-01 全量初审）与 `sg02-*.md`（sg-02 复审确认移交）共 41 条候选；经 2026-11-29 全量复核（html 原串逐条核对＋联网查证）定性：**27 条文字缺陷入本节**，其余见节末“不入表处置／引用年份族（待考）／内容疑误另记”。`html/` 冻结不改，`en/` 忠实照录；中文承载见各行。

| slug | 位置 | 上游原文 | 缺陷定性 | 参考读法 | 中文承载 | 凭证 |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| habermas | §6（en L432） | `Commentators are dividend on this point` | ①排印手误（dividend→divided） | `Commentators are divided on this point` | 译文作“评论者们在此点上有分歧”，不涉英文原形，无需译注 | 核对 html 原串（2026-11-29）；sg-01／sg-02 双轮移交 |
| habermas | §1（en L153） | `the basic form or rationality` | ①排印手误（or→of） | `the basic form of rationality` | 译文作“理性的基本形式”，无需译注 | html 原串；同句后半 `the basic form of action` 平行佐证（2026-11-29） |
| habermas | §2（en L155） | `upon which he instrumental use of language` | ①排印手误（he→the） | `upon which the instrumental use of language` | 译文作“工具性的语言运用”，无需译注 | html 原串（2026-11-29） |
| habermas | §3（U） 条文（en L296） | `(and these consequences are preferred to those of known alternative possibilities (1983 [1990: 65]).` | ①排印（内层括号缺右括号） | `…known alternative possibilities) (1983 [1990: 65]).` | 译文引块按中文标点闭合，无需译注 | html 括号计数（开 2／闭 1）（2026-11-29） |
| habermas | §5（en L366） | `not legally or political regulated` | ①排印手误（political→politically） | `not legally or politically regulated` | 译文作“不受法律或政治规制”，无需译注 | html 原串（2026-11-29） |
| habermas | §5（en L374） | `stems from direction of the Rochester School` | ①排印（缺定冠词） | `stems from the direction of the Rochester School` | 译文作“来自罗切斯特学派的方向”，无需译注 | html 原串（2026-11-29） |
| habermas | §7（en L442） | `Plotinus, Augustin, Aquinas` | ①拼写（Augustin→Augustine） | `Plotinus, Augustine, Aquinas` | 译文作“奥古斯丁”，无需译注 | html 原串（2026-11-29） |
| habermas | §1（en L85） | `three basic modes of speech which forms the basis` | ①语法（主谓不一致） | `three basic modes of speech which form the basis` | 译文作“构成……分类的基础”，无需译注 | html 原串；主语复数 modes（2026-11-29） |
| logic-preference | §2 R3 替换规则（en L48） | `and \(\psi\) is similar to \(\psi\) in all respects except one` | ①排印／公式（自我指涉） | `and \(\psi\) is similar to \(\varphi\) in all respects except one` | 译文按正确读法作“ψ 除一点外与 φ 完全相同”，译者注释①（R3 条目末锚点） | html R3 条原文；同节 R2 作 `ψ is similar to φ`（2026-11-29） |
| logic-preference | §3 公理表 Gen 条（en L282） | `Gen. \(U\varphi,\) for all propositional tautologies.` | ①纯排版标点（公式内逗号收尾） | `Gen. \(U\varphi\) for all propositional tautologies.` | 译文按参考读法去公式内逗号，无需译注 | html 原串（2026-11-29） |
| environmental-aesthetics | §1（en L22） | `distinterestedness` | ①拼写 | `disinterestedness` | 译文作“无利害性”，无需译注 | html 原串（2026-11-29） |
| environmental-aesthetics | §1（en L32） | `Scientific figures such George Perkins Marsh` | ①排印（缺 as） | `Scientific figures such as George Perkins Marsh` | 译文作“诸如乔治·珀金斯·马什”，无需译注 | html 原串（2026-11-29） |
| environmental-aesthetics | §2（en L64） | `knowledge about art history and art criticism so for works of art` | ①排印（动词缺失） | `knowledge about art history and art criticism does for works of art` | 译文按正确读法作“……之于艺术作品”，无需译注 | html 原串；句法平行 “in the way in which … does for”（2026-11-29） |
| environmental-aesthetics | §3（en L84） | `What is needed is to properly assess human artifacts … is information about` | ①语法（冗余 is） | `What is needed to properly assess human artifacts … is information about` | 译文按正确读法，无需译注 | html 原串（2026-11-29） |
| environmental-aesthetics | §3（en L126） | `promotion of wide array of different types of Art` | ①语法（缺冠词） | `promotion of a wide array of different types of Art` | 译文作“促进各种艺术”，无需译注 | html 原串（2026-11-29） |
| environmental-aesthetics | §3（en L140） | `obviously closed related to the NEM` | ①排印手误（closed→closely） | `obviously closely related to the NEM` | 译文作“明显密切相关”，无需译注 | html 原串（2026-11-29） |
| environmental-aesthetics | §4（en L156） | `Paden concludes that that suitably understood` | ①排印（重复 that） | `Paden concludes that, suitably understood,` | 译文作“帕登总结说”，无需译注 | html 原串（2026-11-29） |
| environmental-aesthetics | §4（en L160） | `a la Kant` | ①格式（缺重音） | `à la Kant` | 译文作“依康德的方式”，无需译注 | html 原串（2026-11-29） |
| environmental-aesthetics | §4（en L176） | `albeit a “a sad beauty, perhaps even a terrible one”` | ①排印（重复冠词 a） | `albeit “a sad beauty, perhaps even a terrible one”` | 译文照录引语，无需译注 | html 原串（2026-11-29） |
| environmental-aesthetics | §4（en L184） | `for a interesting auditory example` | ①语法（a→an） | `for an interesting auditory example` | 译文作“有趣的听觉例子”，无需译注 | html 原串（2026-11-29） |
| action | §1（en L28） | `Wittgensteineans` | ①拼写 | `Wittgensteinians` | 译文作“维特根斯坦主义者”，无需译注 | html 原串（2026-11-29） |
| action | §5.4（en L278） | `bite the bullets` | ①排印（习语单数） | `bite the bullet` | 译文作“硬着头皮接受”，无需译注 | html 原串（2026-11-29） |
| action | §6（en L348） | `concluding that that the aim of labour` | ①排印（重复 that） | `concluding that the aim of labour` | 译文作“得出结论认为劳动的目的”，无需译注 | html 原串（2026-11-29） |
| action | §8（en L422） | `voluntary (\emph{hekusion})` | ①转写（hekusion→hekousion） | `voluntary (hekousion)`（ἑκούσιον） | 译文照录括注，无需译注 | html 原串；Aristotle 希腊语 ἑκούσιον 标准转写（2026-11-29） |
| axiom-choice | §1 年表 1936 条（en L73） | `(Lindenbaum and Tarski 1938)` | ②同页自相矛盾（引注作者名与同条内文及书目不一致） | `(Lindenbaum and Mostowski 1938)` | 译文照录引注；译者注释①（§1 年表该条内锚点） | html 同条内文 `Lindenbaum and Mostowski`；书目 `lindenbaum-1938` 为 Lindenbaum & Mostowski；PhilPapers LINBDU、IEP“Lindenbaum”条、*JSL* 4(1) 1939 书评均作 Lindenbaum–Mostowski（2026-11-29 联网） |
| axiom-choice | §1 年表 1926 条（en L72） | `as a version of *AC* . (Hilbert 1926).` | ①纯排版（句点错位＋悬空空格） | `as a version of *AC* (Hilbert 1926).` | 译文按中文标点规范化，无需译注 | html 原串（2026-11-29） |
| kokugaku-school | §3.2（en L168） | `visible world (arahaniyo)` | ①转写（arahaniyo→utsushiyo） | `visible world (utsushiyo)`（顕世／現世） | 译文照录括注，无需译注 | html 原串；國學院大學 Encyclopedia of Shinto“Utsushiyo”（亦作顕世）、デジタル大辞泉“現し世（ウツシヨ）”、ja.wikipedia“現世”（2026-11-29 联网） |

### 不入表处置（同批移交候选）

| 项 | 定性 | 处置 |
| ---- | ---- | ---- |
| logic-preference F2（en L607）`preference logics \(p\geq^{\forall\exists}q\) and conditional logics` | 句法可读，公式可为偏好逻辑示例符号；无充分证据判为误粘 | 保留待考（不判缺陷、不改 en、不加注） |
| environmental-aesthetics E5（en L92）“mixedenvironments 连写” | **假阳性**：html 实为 `mixed\nenvironments`（行内换行），en/ 作 “mixed environments” | 撤销 |
| environmental-aesthetics E8（en L152）“nature”s 引号错” | **假阳性**：html 作 `nature&rsquo;s`，en/ 作 “nature’s” | 撤销 |
| newton-principia E1（en L68）标题 `^{[[^note-13]]}` | **转换层**：html 标题无此串；`[[^note-N]]` 系转换标记系统在全库多件（burke、clarke、logical-constants 等）的既有形态 | 不入上游勘误；归转换标记线 |
| action E2／E4／E8（`Mele. 2010`／`Harman 198;1997`／`Santos 2020;)`） | 已在**第十七节**登记 | 去重，不重复入表 |
| digital-art E1（Haugeland “Analog and Analog”） | sg-02 联网证伪（PDC DOI 页、德语重印版作者自述、Katz 2008）：系作者故意标题 | 撤销（sg02-digital-art.md） |

### 引用年份族（待考，不入表）

| 项 | 现象 | 处置理由 |
| ---- | ---- | ---- |
| logic-dynamic E1（en L436） | 正文 “In 2006, Lange and Lutz [2005]”，叙述年份与引用键年份不一致 | 叙述年（事件／宣布年）与文献年可能各有所指，无法判定为上游缺陷（参照本表“二、待考未改”redistribution 先例）；zh 照录 |
| japanese-aesthetics E2（en L166） | 正文 “(Nishida 1990, 135)”，书目 nishida-1992 | 同上（可能分属版本／重印年）；zh 照录 |
| digital-art E2（en L129 vs L332） | 正文 “(TeamLab 2018)”，脚注 teamlab-2008 | 同上；zh 照录 |

### 内容疑误另记（不入文字勘误表；ADR-0076）

| 项 | 疑误 | 承载 |
| ---- | ---- | ---- |
| action E1（en L18） | Libet 实验指标应为准备电位 readiness potential（Bereitschaftspotential）；“action potentials”（动作电位）系另一概念（Schurger et al. 2021, *Trends in Cognitive Sciences*；Triggiani et al. 2023） | 译文照录“动作电位”；**译者注释①**（§1 该句句末锚点） |
| japanese-aesthetics E1（en L88） | “building the golden Tai-an (待庵) tearoom” 史实疑误：待庵为利休所建草庵，非黄金茶室 | **译者注释②**已承载（`fixes-2026-11-28.md` §3） |
| kokugaku-school E1（en L245） | *Jingishiki* 并入《日本书纪》书名标签，结构不当（神祇式属《延喜式》系统） | zh 已按三书并列呈现（`fixes-2026-11-28.md`）；结构性疑点，不判文字缺陷 |

## 二十五、2026-12-08 壳站 CI 链接检查新发现（上游死锚）

> 来源：壳仓 `quality`／`deploy` 工作流连续红灯，`tools/linkcheck.py` 报 17 处“锚点不存在”（`public/en/*`）。逐条回源核验：16 处为**转换层缺陷**（上游 HTML 标题自带短 id，`en/` 镜像丢失该 id，站点按标题文字重算 slug，旧锚点即断）——已在壳仓 builder 继承上游标题 id 修复（`docs` 与 `html/` 均零改动）；1 处为上游自身死锚，登记如下。

| slug | 位置 | 上游原文 | 缺陷定性 | 参考读法 | 中文承载 | 凭证 |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| computational-complexity | note-8（`notes.html`；en `c/computational-complexity.md` L754） | `<a href="../recursive-functions/#1.6">Ackermann function</a>` | ③结构错位（锚点目标缺失：`recursive-functions` 全页无 `1.6` 锚点；§1.6 实际 id 为 `ChurThes`（“Church's Thesis”），而链接文字所指 Ackermann 函数在 §1.4 `AckePeteFunc`） | 目标二义：按链接文字应指 §1.4（`AckePeteFunc`），按节号应指 §1.6（`ChurThes`）。**不猜改** | 该译注随 `computational-complexity` 重译时按定夺结果承载（原句为脚注 8 括注） | 上游 `html/computational-complexity/notes.html` 与 `html/recursive-functions/index.html` 逐锚点对照（2026-12-08）；SEP 线上 notes 页 href 同为 `#1.6` |

**处置**：`html/` 冻结（ADR-0062）、`en/` 忠实照录，故该锚点不改；站点层在壳仓 `tools/linkcheck-ignore.txt` 显式豁免并留证（一条一因）。另 16 处同类断锚已修，修法与验证见 `specs/073-residual-consolidation/results/shell-ci-anchor-fix.md`。

## 二十六、2026-12-13 壳站 CI 链接检查新发现（上游死锚二例）

> 来源：壳仓 `站点部署` 自 2026-12-12 22:02（UTC）起连续红灯，`tools/linkcheck.py` 报 2 处“锚点不存在”（`public/en/*`）。逐条回源并核对现网：两处均为**上游自身死锚**——上游 href 与现网逐字一致，目标页在冻结快照与现网均无该 id。A2.3b（`80fcf762c`）按 ADR-0122 把 SEP 链接本地化后，原本按外链跳过的死锚变为站内链，遂被站内检查捕获。

| slug | 位置 | 上游原文 | 缺陷定性 | 参考读法 | 中文承载 | 凭证 |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| phil-multimodallogic | appendix 补充材料（`appendix.html`；en `p/phil-multimodallogic.appendix.md` L21） | `<a href="../logic-classical/#2">first-order predicate language</a>` | ③结构错位（锚点目标缺失：`logic-classical` 全页无 `2` 锚点；§2 “Language” 实际 id 为 `Lan`） | 按节号与链接文字均指 §2 `Lan`；上游死链，**不猜改 en** | 待该件重译时按 §2（`Lan`）呈现；属链接形态，无需译注 | 上游 `html/phil-multimodallogic/appendix.html` L187；`html/logic-classical/index.html` 全页锚点对照（`Lan`／`Sem` 实存、无 `2`）；2026-12-13 现网 appendix 仍作 `#2`、logic-classical 仍无 `2` 锚点 |
| possibilism-actualism | note-30（`notes.html`；en `p/possibilism-actualism.md` L1147） | `<a href="https://plato.stanford.edu/entries/logic-classical/#Sema">§4 of the entry on classical logic</a>` | ③结构错位（`Sema` 锚点缺失：§4 “Semantics” 实际 id 为 `Sem`） | 按节号指 §4 `Sem`；上游死链，**不猜改 en** | 待重译时按 §4（`Sem`）呈现；属链接形态，无需译注 | 上游 `html/possibilism-actualism/notes.html` L355；`html/logic-classical/index.html` 锚点对照；2026-12-13 现网 notes 仍作 `#Sema`、目标页无 `Sema` |

**处置**：`html/` 冻结（ADR-0062）、`en/` 忠实照录，故两处锚点均不改；壳仓 `tools/linkcheck-ignore.txt` 显式豁免并逐条留证（一条一因）。两处目标按节号均可唯一判定（§2 `Lan`／§4 `Sem`），但按“不猜改”口径仍不在 `en/` 改链；如后续用户裁定允许修锚，可按参考读法落 patch。修法与验证见 `specs/073-residual-consolidation/results/shell-ci-anchor-fix.md` §6。

## 二十七、2026-12-18／19 壳站 CI 链接检查新发现（上游死锚 25 条）

> 来源：073-A2.3 全量归一（`33c1d2bae`）恢复跨页 fragment 后，壳仓 `站点部署` 自 2026-12-16T23:59Z 起连续 6 次在 linkcheck 失败（`broken=36`，去重 35 个 `page|raw` 对）。逐条回源 `html/` 与 SEP 现网复核：**25 个唯一上游死锚**（本表；`imaginative-resistance → imagination#ImagSupp` 同页出现两次，计入 36 与 35 差额）、3 处非标题 id、2 处标题 id 继承失配、2 处归档 URL 本地化时携带旧 fragment（按 ADR-0128 本地化到当前页并丢弃旧归档锚点）、3 处 notes 子锚点误映射属**转换器／builder 缺陷**，已在内容仓转换层与壳仓 builder 修复（不记上游文字勘误）；本表 25 条为上游自身死锚，`html/` 冻结、`en/` 忠实照录，逐条在壳仓 `tools/linkcheck-ignore.txt` 显式豁免（一条一因）。机器可读清单见 `specs/073-residual-consolidation/results/linkcheck-ignore-audit-2026-12-19.tsv`。

| 源页 | 目标锚点 | 上游原文 href | 缺陷定性 | 参考读法 | 中文承载 | 凭证 |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| a/analysis-s3 | b/buridan/ | `#3` | ③锚点目标缺失（上游自身死锚） | 不猜改；`en/` 忠实照录 | 链接形态，无需译注 | `html/buridan/index.html` 无 `3`；2026-12-18 现网仍无；壳仓 ignore 已登记 |
| a/arabic-islamic-natural | c/cosmological-argument/ | `#KalaCosmArgu` | ③锚点目标缺失（上游自身死锚） | 不猜改；`en/` 忠实照录 | 链接形态，无需译注 | `html/cosmological-argument/index.html` 无 `KalaCosmArgu`；2026-12-18 现网仍无；壳仓 ignore 已登记 |
| a/aristotle-natphil | a/aristotle-psychology/ | `#6` | ③锚点目标缺失（上游自身死锚） | 不猜改；`en/` 忠实照录 | 链接形态，无需译注 | `html/aristotle-psychology/index.html` 无 `6`；2026-12-18 现网仍无；壳仓 ignore 已登记 |
| c/causation-counterfactual | c/counterfactuals/ | `#BayeNetwStruEquaCausMode` | ③锚点目标缺失（上游自身死锚） | 不猜改；`en/` 忠实照录 | 链接形态，无需译注 | `html/counterfactuals/index.html` 无 `BayeNetwStruEquaCausMode`；2026-12-18 现网仍无；壳仓 ignore 已登记 |
| d/depiction | g/grice/ | `#Mea` | ③锚点目标缺失（上游自身死锚） | 不猜改；`en/` 忠实照录 | 链接形态，无需译注 | `html/grice/index.html` 无 `Mea`；2026-12-18 现网仍无；壳仓 ignore 已登记 |
| d/depiction | r/reference/ | `#HybThe` | ③锚点目标缺失（上游自身死锚） | 不猜改；`en/` 忠实照录 | 链接形态，无需译注 | `html/reference/index.html` 无 `HybThe`；2026-12-18 现网仍无；壳仓 ignore 已登记 |
| d/depiction | s/science-theory-observation/ | `#HowObsEviMigTheLad` | ③锚点目标缺失（上游自身死锚） | 不猜改；`en/` 忠实照录 | 链接形态，无需译注 | `html/science-theory-observation/index.html` 无 `HowObsEviMigTheLad`；2026-12-18 现网仍无；壳仓 ignore 已登记 |
| d/dynamic-epistemic-appendix-l-probability | l/logic-probability/ | `#ExpProProWitLinCom` | ③锚点目标缺失（上游自身死锚） | 不猜改；`en/` 忠实照录 | 链接形态，无需译注 | `html/logic-probability/index.html` 无 `ExpProProWitLinCom`；2026-12-18 现网仍无；壳仓 ignore 已登记 |
| e/ethics-manipulation | r/respect/ | `#KanAccResForPer` | ③锚点目标缺失（上游自身死锚） | 不猜改；`en/` 忠实照录 | 链接形态，无需译注 | `html/respect/index.html` 无 `KanAccResForPer`；2026-12-18 现网仍无；壳仓 ignore 已登记 |
| e/experimental-aesthetics | e/experimental-philosophy/ | `#DefePrivIntuRathThanThosOrdiExpePart` | ③锚点目标缺失（上游自身死锚） | 不猜改；`en/` 忠实照录 | 链接形态，无需译注 | `html/experimental-philosophy/index.html` 无 `DefePrivIntuRathThanThosOrdiExpePart`；2026-12-18 现网仍无；壳仓 ignore 已登记 |
| f/feminism-law | f/feminist-sex-markets/ | `#ShouSomeSexMarkProh` | ③锚点目标缺失（上游自身死锚） | 不猜改；`en/` 忠实照录 | 链接形态，无需译注 | `html/feminist-sex-markets/index.html` 无 `ShouSomeSexMarkProh`；2026-12-18 现网仍无；壳仓 ignore 已登记 |
| i/ibn-rushd | o/olivi/ | `#SouBod` | ③锚点目标缺失（上游自身死锚） | 不猜改；`en/` 忠实照录 | 链接形态，无需译注 | `html/olivi/index.html` 无 `SouBod`；2026-12-18 现网仍无；壳仓 ignore 已登记 |
| i/ibn-sina-natural | a/arabic-islamic-natural/ | `#CriAtoMinNat` | ③锚点目标缺失（上游自身死锚） | 不猜改；`en/` 忠实照录 | 链接形态，无需译注 | `html/arabic-islamic-natural/index.html` 无 `CriAtoMinNat`；2026-12-18 现网仍无；壳仓 ignore 已登记 |
| i/ibn-sina-natural | a/arabic-islamic-natural/ | `#InfCon` | ③锚点目标缺失（上游自身死锚） | 不猜改；`en/` 忠实照录 | 链接形态，无需译注 | `html/arabic-islamic-natural/index.html` 无 `InfCon`；2026-12-18 现网仍无；壳仓 ignore 已登记 |
| i/imaginative-resistance | i/imagination/ | `#ImagSupp` | ③锚点目标缺失（上游自身死锚） | 不猜改；`en/` 忠实照录 | 链接形态，无需译注 | `html/imagination/index.html` 无 `ImagSupp`；2026-12-18 现网仍无；壳仓 ignore 已登记 |
| l/legal-punishment | c/criminal-law/ | `#CriPubWro` | ③锚点目标缺失（上游自身死锚） | 不猜改；`en/` 忠实照录 | 链接形态，无需译注 | `html/criminal-law/index.html` 无 `CriPubWro`；2026-12-18 现网仍无；壳仓 ignore 已登记 |
| m/material-constitution | i/identity/ | `#8` | ③锚点目标缺失（上游自身死锚） | 不猜改；`en/` 忠实照录 | 链接形态，无需译注 | `html/identity/index.html` 无 `8`；2026-12-18 现网仍无；壳仓 ignore 已登记 |
| m/metaphysical-explanation | e/essential-accidental/ | `#SuspAbouModeEsse` | ③锚点目标缺失（上游自身死锚） | 不猜改；`en/` 忠实照录 | 链接形态，无需译注 | `html/essential-accidental/index.html` 无 `SuspAbouModeEsse`；2026-12-18 现网仍无；壳仓 ignore 已登记 |
| m/moral-cognitivism-embedding-problem-responses | f/fictionalism/ | `#OldProNewBot` | ③锚点目标缺失（上游自身死锚） | 不猜改；`en/` 忠实照录 | 链接形态，无需译注 | `html/fictionalism/index.html` 无 `OldProNewBot`；2026-12-18 现网仍无；壳仓 ignore 已登记 |
| n/natural-properties | d/david-lewis/ | `#5` | ③锚点目标缺失（上游自身死锚） | 不猜改；`en/` 忠实照录 | 链接形态，无需译注 | `html/david-lewis/index.html` 无 `5`；2026-12-18 现网仍无；壳仓 ignore 已登记 |
| p/possible-worlds | l/logic-classical/ | `#4` | ③锚点目标缺失（上游自身死锚） | 不猜改；`en/` 忠实照录 | 链接形态，无需译注 | `html/logic-classical/index.html` 无 `4`；2026-12-18 现网仍无；壳仓 ignore 已登记 |
| p/possible-worlds | p/properties-emergent/ | `#OntEme` | ③锚点目标缺失（上游自身死锚） | 不猜改；`en/` 忠实照录 | 链接形态，无需译注 | `html/properties-emergent/index.html` 无 `OntEme`；2026-12-18 现网仍无；壳仓 ignore 已登记 |
| r/reduction-biology | b/biology-developmental/ | `#NorStaPhePla` | ③锚点目标缺失（上游自身死锚） | 不猜改；`en/` 忠实照录 | 链接形态，无需译注 | `html/biology-developmental/index.html` 无 `NorStaPhePla`；2026-12-18 现网仍无；壳仓 ignore 已登记 |
| r/reduction-biology | s/scientific-reduction/ | `#ModSciRedMin` | ③锚点目标缺失（上游自身死锚） | 不猜改；`en/` 忠实照录 | 链接形态，无需译注 | `html/scientific-reduction/index.html` 无 `ModSciRedMin`；2026-12-18 现网仍无；壳仓 ignore 已登记 |
| t/two-dimensional-semantics-objections-2d | e/experimental-philosophy/ | `#ArguDive` | ③锚点目标缺失（上游自身死锚） | 不猜改；`en/` 忠实照录 | 链接形态，无需译注 | `html/experimental-philosophy/index.html` 无 `ArguDive`；2026-12-18 现网仍无；壳仓 ignore 已登记 |

## 二十八、2026-12-24 083 译本对照新发现（disagreement 同页人名拼写矛盾）

> 来源：083 多语种译本对照通读（`specs/083-multilingual-xref-archive`，葡文第一批 12 条，`results/p15-pt-wave2-2026-12-24.md`）。葡文 SIF 译本 `disagreement#pt.p164` 照录源文拼写 `Jelhe`／`Lasonen-Arnio`；回源核证：`en/d/disagreement.md` L309 正文作 `Jelhe`（应为 `Jehle`）、`Lasonen-Arnio`（应为 `Lasonen-Aarnio`），而同文 L644 脚注 `[^jehle-2009]` 文献条作 `Jehle, David and Brandon Fitelson`——**同页自相矛盾**，属旧口径四类之②；`html/disagreement/index.html` 原始钉同形（`Fitelson and Jelhe`／`Lasonen-Arnio`），确认是上游缺陷而非转换层引入。

| slug | 位置 | 上游原文 | 缺陷定性 | 参考读法 | 中文承载 | 凭证 |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| disagreement | 正文（`en/d/disagreement.md` L309；`html/disagreement/index.html` 同形） | `Fitelson and Jelhe 2009`；`Lasonen-Arnio (2013)` | ②同页自相矛盾（同文脚注 `[^jehle-2009]` 作 `Jehle, David and Brandon Fitelson`；`Lasonen-Aarnio` 为该学者通行拼法，同文 §“Disagreement and Evidential Attenuation”文献亦作 `Lasonen-Aarnio`） | `Jehle`／`Lasonen-Aarnio` | 待 `zh/d/disagreement.md` 译该段时按参考读法呈现并加译注（上游原文如此，系拼写之误） | 页内对照（L309 正文 ↔ L644 脚注）＋`html/` 原始钉同形，2026-12-24 |

**处置**：`html/` 冻结（ADR-0062）、`en/` 忠实照录，故两处人名不改；本表仅登记缺陷与参考读法。083 侧对应 `baseline/xref/eval/ref-errata.tsv` 第 359 行 `handoff=en-errata` 已由本次登记承接。

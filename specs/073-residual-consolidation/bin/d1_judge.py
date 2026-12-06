# -*- coding: utf-8 -*-
"""D1 52 条多义行三证定性。

读 results/d1-rows.tsv，写 results/pool-d1.tsv。
判据（071 §7.1）：语境证（首现词条主题域）、域证（subjectField）、译法证（译法是否本就分列）。
三证齐 → 分行；缺一 → 并键。本表逐行给三证与结论，动作列标明是否写库。

用法：python specs/073-residual-consolidation/bin/d1_judge.py
"""

import csv
import io
import os
import sys

sys.stdout.reconfigure(encoding="utf-8")
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
RES = os.path.join(ROOT, "specs", "073-residual-consolidation", "results")

# 键 → (子类, 语境证, 域证, 译法证, 结论, 动作, 备注)；键为稳定身份，行号随登记册增删漂移
# 子类：V＝同概念异形/异语；P＝同域对举/成套；N＝同一人物异名/异写
J = {
    'autexousion': ("V", "同首现 cambridge-platonists（SEP 同段并用 autexousion 与 autoexousy）", "同域：西方哲学史.近代哲学", "同一译法“自主能力”，括注主形", "并键", "维持（已合并，无写库）", "原文列二形为同文异形，非二义"),
    'ʿamalī / naẓarī': ("P", "同首现 arabic-islamic-phil-math（法拉比数学二分）", "同域：哲学传统.伊斯兰哲学", "译法并列“应用的／理论的”", "并键", "维持（已合并，无写库）", "成对对举，按语境分流"),
    'Cārvāka / Lokāyata': ("V", "同首现 jayaraasi（同一学派二名）", "同域：哲学传统.印度哲学", "同一译法“顺世论”", "并键", "维持（已合并，无写库）", "Cārvāka 与 Lokāyata 为同一唯物论派异名"),
    'Chunqiu': ("V", "术语会话种子＋058 语料（汉名与英译别称）", "域未定（首现为语料／种子）", "同一译法《春秋》", "并键", "维持（已合并，无写库）", "Spring and Autumn Annals 为英译别称，非第二义"),
    'clinamen (swerve)': ("V", "同首现 epicurus（拉丁 clinamen／希腊 παρέγκλισις 同指）", "同域：西方哲学史.古代哲学", "同一译法“偏斜”", "并键", "维持（已合并，无写库）", "同概念异语"),
    'correct / incorrect conventional': ("P", "同首现 epistemology-language-tibetan（藏传中观二谛一对）", "同域：哲学传统.中国哲学", "译法并列“正世俗／倒世俗”", "并键", "维持（已合并，无写库）", "成对术语；042 既有 FLAG 裁定维持"),
    'definiens / definiendum / definitional basis': ("P", "同首现 epistemology-language-tibetan（藏传量论三项成套）", "同域：哲学传统.中国哲学", "译法并列“能表／所表／表基”", "并键", "维持（已合并，无写库）", "原文列仅二形（表基无藏文转写），键三项为成套登记"),
    'esse essentiae / esse in effectu': ("P", "同首现 simon-faversham（阿维森纳本质／效果存在对举）", "同域：西方哲学史.中世纪哲学", "译法并列“本质之存在／效果中的存在”", "并键", "维持（已合并，无写库）", "同域对举"),
    'hongaku / honkyō': ("P", "同首现 kokugaku-school（大国隆正本学／本教二概念）", "同域：哲学传统.日本哲学", "译法并列“本学/本教”", "并键", "维持（已合并，无写库）", "同域对举"),
    'hwalgu/sagu': ("P", "同首现 korean-buddhism（禅林话头活句／死句一对）", "同域：哲学传统.韩国哲学", "译法并列“活句/死句”", "并键", "维持（已合并，无写库）", "成对术语"),
    'incipit/desinit': ("P", "语料回收（marsilius-inghen 首译；中世纪逻辑起止一对）", "同域：西方哲学史.中世纪哲学", "译法并列“开始存在／停止存在”", "并键", "维持（已合并，无写库）", "同域对举"),
    'latitudo / longitudo': ("P", "同首现 nicole-oresme（奥雷斯姆坐标二轴）", "同域：西方哲学史.中世纪哲学", "译法并列“纬度／经度（强度／延展）”", "并键", "维持（已合并，无写库）", "成对术语"),
    'Liji': ("V", "同首现 han-dynasty（汉名与英译别称）", "同域：哲学传统.中国哲学", "同一译法《礼记》", "并键", "维持（已合并，无写库）", "Book of Rites 为英译别称"),
    'Liu yi / Liu jing': ("P", "同首现 chinese-phil-science（六艺／六经并称）", "同域：哲学传统.中国哲学", "译法并列“六艺/六经”", "并键", "维持（已合并，无写库）", "缺域证（同域），按 7.1 并键；两名为并称而非全同，D3 组 23 另判与 Six Arts 关系"),
    'Mīmāṃsā / Pūrva Mīmāṃsā': ("V", "同首现 kumaarila（Mīmāṃsā 与 Pūrva Mīmāṃsā 同派全称/简称）", "同域：哲学传统.印度哲学", "译法并列“弥曼差／前弥曼差”", "并键", "维持（已合并，无写库）", "D3 组 19：重复行 Mīmāṃsā（L5074）并入本行"),
    'monē / proodos / epistrophē': ("P", "同首现 john-italos（新柏拉图三重运动成套）", "同域：西方哲学史.中世纪哲学", "译法并列“静驻／流出／回返”", "并键", "维持（已合并，无写库）", "成套术语；与单词条 epistrophe／prohodos 并存见 D3"),
    'paradeigma / homoiotes': ("P", "同首现 reasoning-analogy（亚里士多德修辞二论证对举）", "同域：科学、逻辑与数学.逻辑学与逻辑哲学", "译法并列“例证论证／例似论证”", "并键", "维持（已合并，无写库）", "同域对举"),
    'physiologos / physiologoi': ("V", "同首现 alcmaeon（单数／复数同指）", "同域：西方哲学史.古代哲学", "同一译法“论自然者”", "并键", "维持（已合并，无写库）", "单复数异形"),
    'potentia dei absoluta / ordinata': ("P", "同首现 kilvington（上帝绝对／有序能力对举）", "同域：西方哲学史.中世纪哲学", "译法并列“绝对能力/有序能力”", "并键", "维持（已合并，无写库）", "同域对举"),
    'praxis / theôria / lexis': ("P", "同首现 olympiodorus（亚历山大里亚注疏体三分）", "同域：西方哲学史.古代哲学", "译法并列三项", "并键", "维持（已合并，无写库）", "成套术语；与 praxis／theōria 单词条并存见 D3 组 9／10"),
    'radical evil': ("V", "同首现 evil-kinds-origins（同段并见 Hang zum Bösen 与 radix）", "同域：价值理论.元伦理学", "同一译法“根本恶”（亦作“根本的恶”）", "并键", "维持（已合并，无写库）", "radix 为词根注记、Hang zum Bösen 为倾向表述，均非第二义；propensity to evil 单列与否留 Z 复评"),
    'śabda / āgama': ("P", "同首现 jayaraasi（声量／圣典量对举）", "同域：哲学传统.印度哲学", "译法并列“声量／圣典量”", "并键", "维持（已合并，无写库）", "与 śabda（L7290）单词条并存见 D3 组 20"),
    'scientia necessaria / ad utrumlibet': ("P", "同首现 kilvington（必然／两可知识对举）", "同域：西方哲学史.中世纪哲学", "译法并列“必然知识/两可知识”", "并键", "维持（已合并，无写库）", "同域对举"),
    'significatum totale / significatum adaequatum': ("P", "同首现 nicole-oresme（总体／充分意谓对举）", "同域：西方哲学史.中世纪哲学", "译法并列“总体意谓／充分意谓”", "并键", "维持（已合并，无写库）", "同域对举"),
    'sophisma/sophismata': ("V", "同首现 kilvington（sophisma／sophismata 单复数）", "同域：西方哲学史.中世纪哲学", "同一译法“诡辩题”", "并键", "维持（已合并，无写库）", "与 sophism(sophisma) 并存见 D3 组 8"),
    'stare decisis / ratio decidendi': ("P", "同首现 reasoning-analogy（判例法二概念对举）", "同域：科学、逻辑与数学.逻辑学与逻辑哲学（首现锚点）", "译法并列“遵循先例／判决理由”", "并键", "维持（已合并，无写库）", "实际属法哲学；首现锚点可疑，记 D7 留项"),
    'syncategorematica / synsemantica': ("V", "同首现 reism（拉丁／希腊化二名）", "同域：科学、逻辑与数学.逻辑学与逻辑哲学", "译法并列“非范畴词／伴语义词”", "并键", "维持（已合并，无写库）", "同概念异名"),
    'ulūhiyya / ilāhiyya': ("V", "同首现 ibn-taymiyya（阿拉伯语二形同指神性）", "同域：哲学传统.伊斯兰哲学", "同一译法“神性”", "并键", "维持（已合并，无写库）", "042 既有撞形豁免（与 divine nature）"),
    'universal-man': ("V", "同首现 sharpe（拉丁二形同指共相之人）", "同域：西方哲学史.中世纪哲学", "同一译法“共相之人”", "并键", "维持（已合并，无写库）", "同概念异形"),
    'velle / nolle / non-velle': ("P", "同首现 kilvington（意志三态成套）", "同域：西方哲学史.中世纪哲学", "译法并列“意愿/不意愿/不愿”", "并键", "维持（已合并，无写库）", "成套术语"),
    'wahmī / mawhūm': ("P", "同首现 arabic-islamic-phil-math（估量性／被想象物对举）", "同域：哲学传统.伊斯兰哲学", "译法并列“估量性的／被想象物”", "并键", "维持（已合并，无写库）", "同域对举"),
    'xing er shang / xing er xia': ("P", "同首现 zhu-xi（形上／形下对举）", "同域：哲学传统.中国哲学", "译法并列“形而上／形而下”", "并键", "维持（已合并，无写库）", "成对术语"),
    # 人名表：同一人物异名／异写
    'ʿAbd al-Laṭīf al-Baghdādī': ("N", "同一人物（首现：巴格达／伊斯兰哲学）", "人名表（T050 已裁 B：人名无概念层）", "同一译名，拉丁简形为别名", "并键", "维持（已合并，无写库）", "阿拉伯本名＋拉丁简形"),
    'Bhāviveka': ("N", "同一人物（古印度／中观派）", "人名表（T050 已裁 B）", "同一译名“清辨”", "并键", "维持（已合并，无写库）", "梵文拼写变体"),
    'Cordemoy, Géraud de / Géraud de Cordemoy': ("N", "同一人物（法国／史学）", "人名表（T050 已裁 B）", "同一译名", "并键", "维持（已合并，无写库）", "姓名倒序二形"),
    'Daniel Stoljar': ("N", "同一人物（澳大利亚）", "人名表（T050 已裁 B）", "同一译名“丹尼尔·斯图尔加”", "并键", "维持（已合并，无写库）", "别名二形为旧译异写"),
    'Dashtakī, Ghiyāth al-Dīn Manṣur': ("N", "同一人物（波斯／设拉子）", "人名表（T050 已裁 B）", "同一译名", "并键", "维持（已合并，无写库）", "转写变体"),
    'Ernest Lepore': ("N", "同一人物（美国）", "人名表（T050 已裁 B）", "同一译名“厄尼·莱波雷”", "并键", "维持（已合并，无写库）", "别名二形为旧译异写"),
    'Frances Kamm': ("N", "同一人物（美国）", "人名表（T050 已裁 B）", "同一译名“弗朗西丝·卡姆”，简名为别名", "并键", "维持（已合并，无写库）", "全名＋简名"),
    'Ibn al-Haytham / Alhazen': ("N", "同一人物（阿拉伯）", "人名表（T050 已裁 B）", "同一译名“伊本·海赛姆（阿尔哈增）”", "并键", "维持（已合并，无写库）", "本名＋拉丁通行名"),
    'Ibn Gabirol / Solomon ibn Gabirol / Avicebron': ("N", "同一人物（西班牙／犹太新柏拉图主义）", "人名表（T050 已裁 B）", "同一译名，括注拉丁通行名", "并键", "维持（已合并，无写库）", "本名＋全名＋拉丁名"),
    'Ibn Rushd / Averroes': ("N", "同一人物（西班牙／医学）", "人名表（T050 已裁 B）", "同一译名“伊本·鲁世德（阿威罗伊）”", "并键", "维持（已合并，无写库）", "本名＋拉丁通行名"),
    'Leśniewski, Stanisław / Stanisław Leśniewski': ("N", "同一人物（波兰）", "人名表（T050 已裁 B）", "同一译名“斯坦尼斯瓦夫·莱斯涅夫斯基”", "并键", "维持（已合并，无写库）", "姓名倒序二形"),
    'Novalis': ("N", "同一人物（德国）", "人名表（T050 已裁 B）", "同一译名“诺瓦利斯”", "并键", "维持（已合并，无写库）", "笔名＋本名"),
    'Qummī, Qāḍī Saʿīd': ("N", "同一人物（波斯／库姆）", "人名表（T050 已裁 B）", "同一译名“卡迪·赛义德·库米”", "并键", "维持（已合并，无写库）", "转写变体"),
    'Rae Langton': ("N", "同一人物（澳大利亚／英国）", "人名表（T050 已裁 B）", "同一译名“雷·兰顿”", "并键", "维持（已合并，无写库）", "别名二形为旧译异写"),
    'Shīrāzī, Quṭb al-Dīn': ("N", "同一人物（波斯）", "人名表（T050 已裁 B）", "同一译名“库特布丁·设拉子”", "并键", "维持（已合并，无写库）", "阿拉伯本名＋旧译／旧形"),
    'Stump, Eleonore': ("N", "同一人物（美国）", "人名表（T050 已裁 B）", "同一译名“埃利奥诺·斯顿普”", "并键", "维持（已合并，无写库）", "别名二形为旧译异写"),
    'van Norden, B.W.': ("N", "同一人物（美国）", "人名表（T050 已裁 B）", "同一译名“万百安”", "并键", "维持（已合并，无写库）", "汉名＋英文名"),
    'Vidyānandin': ("N", "同一人物（古印度／耆那教）", "人名表（T050 已裁 B）", "同一译名“毗提耶难陀”", "并键", "维持（已合并，无写库）", "梵文三名同指"),
    'al-Farghānī': ("N", "同一人物（中亚／天文学）", "人名表（T050 已裁 B）", "同一译名“法尔加尼”", "并键", "维持（已合并，无写库）", "阿拉伯本名＋旧形"),
    'al-Battānī': ("N", "同一人物（美索不达米亚／天文学）", "人名表（T050 已裁 B）", "同一译法“巴塔尼”", "并键", "维持（已合并，无写库）", "阿拉伯本名＋旧形"),
}


def main():
    src = os.path.join(RES, "d1-rows.tsv")
    rows = list(csv.reader(io.open(src, encoding="utf-8"), delimiter="\t"))
    header, body = rows[0], rows[1:]
    out = []
    missing = []
    for r in body:
        key = r[2]
        if key not in J:
            missing.append(key)
            continue
        sub, ctx, dom, trans, verdict, action, note = J[key]
        out.append([str(len(out) + 1), r[0], r[1], r[2], r[3], r[4], r[5], r[6], sub, ctx, dom, trans, verdict, action, note])
    if missing:
        raise SystemExit(f"未判定行：{missing}")
    dst = os.path.join(RES, "pool-d1.tsv")
    with io.open(dst, "w", encoding="utf-8", newline="") as f:
        w = csv.writer(f, delimiter="\t", lineterminator="\n")
        w.writerow(["序号", "表", "行", "键", "原文/别名", "译法", "首现", "域", "子类", "语境证", "域证", "译法证", "结论", "动作", "备注"])
        w.writerows(out)
    from collections import Counter
    print("总行数", len(out), "结论", dict(Counter(r[12] for r in out)), "子类", dict(Counter(r[8] for r in out)))
    print("落盘", dst)


if __name__ == "__main__":
    main()

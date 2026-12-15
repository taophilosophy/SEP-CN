#![forbid(unsafe_code)]
//! `sep`：阶段轨迁移的 Rust 内核入口（064 R2）。
//!
//! 本文件只建骨架与统一输出层；具体判据在 R3–R7 逐项迁移，未迁移项显式返回
//! 数据错误（exit 3），不静默成功。契约：
//! - 退出码：0 成功／1 违例／2 输入缺失／3 数据错误；
//! - `--json` 输出 `{tool,command,ok,exit_code,warnings,errors,data}`；
//! - 告警只进 `warnings`，不改变退出码。

use clap::{Parser, Subcommand};
use serde::Serialize;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

pub mod assembly;
mod axis;
mod backfill;
mod campaign;
mod catalog_bundle;
mod catalog_snapshot;
mod checks;
mod compare;
mod convert_extract;
mod detect_updates;
mod drift_scan;
mod fetch;
mod golden;
mod html_entities;
mod http;
mod journal;
mod journal_migrate;
mod journal_view;
mod mech_audit;
pub mod merkle;
mod parser;
mod patch_pool;
mod progress;
mod qa_sample;
mod qchain;
mod rebuild_catalog;
mod registry_azsort;
mod replay_state;
mod specs_index;
mod stage_of;
mod summary_sync;
mod sync_guard;
mod task;
mod term_hood;
mod term_pairing;
pub mod termbase;
mod yuanwen;

pub const EXIT_OK: i32 = 0;
pub const EXIT_VIOLATION: i32 = 1;
pub const EXIT_INPUT_MISSING: i32 = 2;
pub const EXIT_DATA_ERROR: i32 = 3;

#[derive(Debug, Clone, Serialize)]
pub struct Diagnostic {
    pub level: &'static str,
    pub code: String,
    pub message: String,
}

impl Diagnostic {
    pub fn warn(code: &str, message: impl Into<String>) -> Self {
        Self {
            level: "warn",
            code: code.to_string(),
            message: message.into(),
        }
    }

    pub fn error(code: &str, message: impl Into<String>) -> Self {
        Self {
            level: "error",
            code: code.to_string(),
            message: message.into(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct Envelope {
    pub tool: &'static str,
    pub command: String,
    pub ok: bool,
    pub exit_code: i32,
    pub warnings: Vec<Diagnostic>,
    pub errors: Vec<Diagnostic>,
    pub data: Value,
}

impl Envelope {
    pub fn new(command: impl Into<String>, exit_code: i32) -> Self {
        Self {
            tool: "sep",
            command: command.into(),
            ok: exit_code == EXIT_OK,
            exit_code,
            warnings: Vec::new(),
            errors: Vec::new(),
            data: Value::Null,
        }
    }

    pub fn with_warnings(mut self, warnings: Vec<Diagnostic>) -> Self {
        self.warnings = warnings;
        self
    }

    pub fn with_errors(mut self, errors: Vec<Diagnostic>) -> Self {
        self.errors = errors;
        self
    }

    pub fn with_data(mut self, data: Value) -> Self {
        self.data = data;
        self
    }

    /// 告警不得改变退出码；只有 errors 与 exit_code 自身决定成败。
    pub fn is_ok(&self) -> bool {
        self.exit_code == EXIT_OK && self.errors.is_empty()
    }
}

#[derive(Debug, Parser)]
#[command(name = "sep", version, about = "SEP-CN 稳态判据内核（064 迁移轨）")]
pub struct Cli {
    /// 结构化输出
    #[arg(long, global = true)]
    pub json: bool,
    /// 不打印 stdout（告警与错误仍走 stderr；退出码照旧）
    #[arg(long, global = true)]
    pub quiet: bool,
    /// 仓库根目录（默认当前目录）
    #[arg(long, global = true, default_value = ".")]
    pub root: PathBuf,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
#[allow(clippy::large_enum_variant)]
pub enum Command {
    /// 判据检查（R3–R4 迁移）
    Check {
        /// 并行运行全部已迁移判据（T065）
        #[arg(long)]
        all: bool,
        /// 与 --all 连用：内嵌各判据完整 data
        #[arg(long)]
        full: bool,
        /// 输出 CI 门禁矩阵清单（JSON）
        #[arg(long)]
        list_gates: bool,
        #[command(subcommand)]
        command: Option<CheckCommand>,
    },
    /// 抓取（R5 迁移）
    Fetch {
        /// 只抓单个词条
        #[arg(long)]
        only: Option<String>,
        /// 并发配置 A=16／B=64
        #[arg(long)]
        config: Option<String>,
        /// 全库
        #[arg(long)]
        all: bool,
        /// 只计数不抓取
        #[arg(long)]
        dry_run: bool,
        #[arg(long)]
        limit: Option<usize>,
        #[arg(long)]
        resume: bool,
        #[arg(long)]
        no_convert: bool,
        #[command(subcommand)]
        command: Option<FetchCommand>,
    },
    /// 本地垃圾清理（R3 迁移）
    Clean {
        #[arg(long)]
        check: bool,
        #[arg(long)]
        strict: bool,
        #[arg(long)]
        go: bool,
        /// 缓存清理模式（默认干跑）
        #[arg(long)]
        cache: bool,
        /// 允许删除 sep-core/target（丢失增量编译与 release 二进制）
        #[arg(long)]
        include_target: bool,
        /// 允许删除 .mimosa 安全扫描缓存（约 90 万文件）
        #[arg(long)]
        include_mimosa: bool,
        /// 允许删除 state/ 运行报告（30 天保留）
        #[arg(long)]
        include_state: bool,
        /// 允许删除 script/ 会话草稿（7 天保留）
        #[arg(long)]
        include_script: bool,
        /// 允许删除站点产物（.vitepress/dist、public/mathjax）
        #[arg(long)]
        include_site: bool,
    },
    /// 六轴审计（R7 迁移）
    Audit {
        /// 轴名 q1–q6（T093 编排）
        #[arg(long)]
        axis: Option<String>,
        /// 强制串行（默认并行）
        #[arg(long)]
        serial: bool,
        #[command(subcommand)]
        command: Option<AuditCommand>,
    },
    /// 自检：启动 tokio multi-thread 与 rayon 线程池
    Selftest,
    /// B3 逆向装配（T056）：B3.1 往返判官与 B3.2 页面判定
    Assemble {
        #[command(subcommand)]
        command: AssembleCommand,
    },
    /// 任务状态机与建账交割（1.3 阶段迁移）
    Task {
        #[command(subcommand)]
        command: TaskCommand,
    },
    /// 双机同步护栏（T068）
    Sync {
        #[command(subcommand)]
        command: SyncCommand,
    },
    /// 全量回源 sha 核对（1.3 阶段迁移，批量只读审计）
    DriftScan {
        #[arg(long)]
        limit: Option<usize>,
        #[arg(long, num_args = 1..)]
        only: Option<Vec<String>>,
        #[arg(long, default_value_t = 64)]
        channels: usize,
        #[arg(long)]
        report: bool,
    },
    /// 段落级变更比较（1.3 阶段迁移）
    Compare {
        slugs: Vec<String>,
        /// 指定新快照 HTML（跳过抓取，仅单 slug）
        #[arg(long)]
        html: Option<String>,
        /// 指定新包目录（含 index.html 与次级页；主件未变时按 bundle sha 判定）
        #[arg(long)]
        bundle: Option<String>,
        /// en lint 超限即红（compare 用 3；默认只报告）
        #[arg(long = "en-lint-gate")]
        en_lint_gate: bool,
    },
    /// 阶段派生视图（1.3 阶段迁移）
    Stage {
        slug: Option<String>,
        #[arg(long)]
        all: bool,
        #[arg(long)]
        node: Option<String>,
    },
    /// 进度汇总，生成 zh/PROGRESS.md（1.3 阶段迁移）
    Progress {
        /// 输出路径（默认 zh/PROGRESS.md）
        #[arg(long)]
        out: Option<String>,
    },
    /// 批次调度与全局统计（specs/005）
    Campaign {
        #[command(subcommand)]
        command: campaign::CampaignCommand,
    },
    /// ISO 5060 人工抽样计划（T038）
    QaSample {
        doc: String,
        #[arg(long = "min-ratio", default_value_t = 0.1)]
        min_ratio: f64,
        #[arg(long = "min-segments", default_value_t = 20)]
        min_segments: usize,
    },
    /// 六轴编排（只编排不裁判；T038）
    Qchain {
        paths: Vec<String>,
        #[arg(long)]
        all: bool,
        #[arg(long)]
        gate: bool,
        #[arg(long)]
        out: Option<String>,
    },
    /// 机械替换回溯审计（T038）
    MechAudit {
        slugs: Vec<String>,
        #[arg(long, default_value = "")]
        since: String,
        #[arg(long, default_value = "")]
        marker: String,
        #[arg(long)]
        out: Option<String>,
    },
    /// 上游变更检测（1.3 阶段迁移）
    DetectUpdates {
        #[arg(long = "new-html")]
        new_html: Option<String>,
        #[arg(long)]
        feed: Option<String>,
        #[arg(long, default_value_t = 3)]
        months: i64,
        #[arg(long)]
        archinfo: bool,
        #[arg(long = "archinfo-max", default_value_t = 60)]
        archinfo_max: usize,
        #[arg(long, num_args = 1..)]
        only: Option<Vec<String>>,
        #[arg(long)]
        out: Option<String>,
        #[arg(long)]
        md: Option<String>,
        #[arg(long = "verify-web")]
        verify_web: bool,
        #[arg(long = "no-write")]
        no_write: bool,
        /// en lint 超限即红（退出码 1；默认只报告）
        #[arg(long = "en-lint-gate")]
        en_lint_gate: bool,
        #[arg(long)]
        quiet: bool,
    },
    /// 目录与规格索引（1.1 阶段迁移）
    Specs {
        #[command(subcommand)]
        command: SpecsCommand,
    },
    /// 目录域工具（1.1 阶段迁移）
    Catalog {
        #[command(subcommand)]
        command: CatalogCommand,
    },
    /// 转换器（1.2 阶段迁移）
    Convert {
        #[command(subcommand)]
        command: ConvertCommand,
    },
    /// 黄金案例回放（070-5 T040）
    Golden {
        /// 单个案例名
        case: Option<String>,
        /// 回放全部案例
        #[arg(long)]
        all: bool,
        /// 列出案例与映射状态
        #[arg(long)]
        list: bool,
        /// 只校验映射覆盖，不执行
        #[arg(long)]
        check_map: bool,
    },
    /// journal 派生视图（1.3 阶段迁移）
    Journal {
        #[command(subcommand)]
        command: JournalCommand,
    },
    /// 登记表 TBX（069 WP-01 起）
    Termbase {
        #[command(subcommand)]
        command: termbase::TermbaseCommand,
    },
    /// Merkle manifest（069 T099／T102：判据的定位层）
    Merkle {
        #[command(subcommand)]
        command: merkle::MerkleCommand,
    },
    /// 登记册维护（T068）
    Registry {
        #[command(subcommand)]
        command: RegistryCommand,
    },
}

#[derive(Debug, Subcommand)]
pub enum RegistryCommand {
    /// A–Z 分节重排（默认干跑；`--apply` 写回）
    Azsort {
        paths: Vec<String>,
        #[arg(long)]
        apply: bool,
        #[arg(long = "allow-dirty")]
        allow_dirty: bool,
    },
    /// 预建审定条目配对索引（ADR-0088；gzip 落盘）
    PairIndex {
        #[arg(long)]
        out: Option<String>,
        #[arg(long = "std-out")]
        std_out: Option<String>,
    },
}

#[derive(Debug, Subcommand)]
pub enum SyncCommand {
    /// fetch + rebase origin/main，拉后核对判弃
    Pull,
    /// 显示未推送提交（收工自查）
    Status,
}

#[derive(Debug, Subcommand)]
pub enum ConvertCommand {
    /// 原始 HTML → 带节号块序列文本
    Extract {
        slugs: Vec<String>,
        /// 单词条输出路径
        #[arg(long)]
        to: Option<String>,
    },
    /// 输出词条原始块序列（调试／对照）
    Blocks { slug: String },
    /// 对某块执行行内转换（调试／对照）
    Inline {
        slug: String,
        #[arg(long, default_value_t = 0)]
        index: usize,
    },
    /// 对全部块执行行内转换（调试／对照）
    InlineAll { slug: String },
    /// 块渲染为 Markdown（调试／对照，不写盘）
    Render { slug: String },
    /// notes.html → 脚注定义（调试／对照，不写盘）
    Notes { slug: String },
    /// 正文引用建键与链接（调试／对照，不写盘）
    Citations { slug: String },
    /// 完整词条转换（默认 dry-run；--write 写 `en/<letter>/<slug>.md`）
    Entry {
        slug: String,
        #[arg(long)]
        write: bool,
        /// 启用 ADR-0121 格式归一（默认关闭；试金石用）
        #[arg(long)]
        normalize: bool,
    },
    /// 全库转换（默认 dry-run；--write 单进程串行写 en 与 baseline）
    All {
        #[arg(long)]
        write: bool,
        /// 启用 ADR-0121 格式归一
        #[arg(long)]
        normalize: bool,
        /// 从该 slug 起续跑（含）
        #[arg(long)]
        from: Option<String>,
    },
    /// 全库重放：逐件与 en/ 现有镜像比对
    CheckAll {
        /// 与 en/ 的归一镜像（ADR-0121）比对（12-07 全量归一后的生产口径）
        #[arg(long)]
        normalize: bool,
    },
    /// zh/SUMMARY.md → en/SUMMARY.md 镜像（默认 dry-run）
    Summary {
        #[arg(long)]
        write: bool,
    },
}

#[derive(Debug, Subcommand)]
pub enum CatalogCommand {
    /// 官方目录基线同步（默认只比对；--write 写回）
    Snapshot {
        /// contents.html 快照文件名（默认最新）
        #[arg(long)]
        snap: Option<String>,
        /// 写回基线
        #[arg(long)]
        write: bool,
    },
    /// 账⊕骨架⊕池重放并与快照 sha256 对比
    Rebuild {
        /// contents.html 快照文件名（默认最新）
        #[arg(long)]
        snap: Option<String>,
        /// 从快照生成骨架账＋残差池
        #[arg(long)]
        build: bool,
        /// 从快照产临时账（需 --out）
        #[arg(long = "build-account")]
        build_account: bool,
        /// --build-account 输出路径
        #[arg(long)]
        out: Option<String>,
        /// --build 骨架账输出（默认 baseline/catalog-skeleton.json）
        #[arg(long = "skeleton-out")]
        skeleton_out: Option<String>,
        /// --build 残差池输出（默认 baseline/catalog-residual.json）
        #[arg(long = "residual-out")]
        residual_out: Option<String>,
    },
    /// catalog `bundle`：包内文件＋sha256 有序清单（默认干跑；--write 写正本与投影）
    Bundle {
        /// 写回 catalog.json 并生成 baseline/bundles.json 投影（须全量）
        #[arg(long)]
        write: bool,
        /// 只比对现有 bundle 与盘面（有差异退出 1）
        #[arg(long)]
        check: bool,
        /// 限定 slug（只读；可与 --check 连用）
        #[arg(long = "slug")]
        slug: Vec<String>,
    },
    /// SUMMARY 全量对比 → catalog-verdict.json
    SummaryReport,
    /// 新增词条桩：SUMMARY 插入＋建桩＋baseline＋转换
    SummaryAdd {
        slug: String,
        #[arg(long = "title-zh")]
        title_zh: String,
        #[arg(long)]
        file: Option<String>,
        /// 1.1 门：转换后对受影响 en 件只读复检，红则退 1（073-A2.2b）
        #[arg(long = "en-lint-gate")]
        en_lint_gate: bool,
    },
    /// 删除词条：SUMMARY 行＋stub＋baseline（默认 dry-run）
    SummaryRemove {
        slug: String,
        #[arg(long)]
        yes: bool,
    },
    /// 词条改名：git mv＋全库链接改写（默认 dry-run）
    SummaryRename {
        slug: String,
        #[arg(long = "new-slug")]
        new_slug: String,
        #[arg(long)]
        yes: bool,
    },
    /// mu-lu-s 去重
    MuLuSDedupe,
    /// 存量文件名 → slug 改名计划（dry-run JSON）
    MigratePlan,
}

#[derive(Debug, Subcommand)]
pub enum SpecsCommand {
    /// 生成或校验 specs/README.md 索引
    Index {
        /// 只校验，不写盘
        #[arg(long)]
        check: bool,
    },
}

#[derive(Debug, Subcommand)]
pub enum DivergenceCommand {
    /// 登记批准分歧
    Register {
        paths: Vec<String>,
        #[arg(long)]
        commit: Option<String>,
        #[arg(long)]
        reason: Option<String>,
    },
    /// 注销分歧登记（留 tombstone）
    Unregister {
        path: String,
        #[arg(long)]
        reason: Option<String>,
    },
    /// 概览
    List,
    /// 逆向补丁搬运（三方合并；快照归档、钉前移、账目更新）
    Carry {
        path: String,
        #[arg(long)]
        new: String,
        #[arg(long)]
        merged: Option<String>,
    },
}

#[derive(Debug, Subcommand)]
pub enum JournalCommand {
    /// 折叠 journal 的 pass 集合，输出派生计数
    View,
    /// 从 journal 重放状态，与 tasks.state 逐条对照（诊断）
    Replay,
    /// 一次性迁移：tasks.steps → journal（默认干跑，--go 才写）
    Migrate {
        #[arg(long)]
        go: bool,
        /// 报告输出路径
        #[arg(long)]
        report: Option<String>,
    },
}

#[derive(Debug, Subcommand)]
#[allow(clippy::large_enum_variant)]
pub enum TaskCommand {
    /// 输出任务 JSON
    Show { slug: String },
    /// 置空：仅留 H1，state → cleared（1.3.2）
    Clear { slug: String },
    /// 打回 pending：质量返工或上游同步（1.3.1）
    Reopen {
        slug: String,
        #[arg(long)]
        reason: String,
        #[arg(long, default_value = "?")]
        actor: String,
        #[arg(long = "upstream-sync")]
        upstream_sync: bool,
        /// en lint 超限即红（退出码 3；默认只报告；仅 `--upstream-sync` 生效）
        #[arg(long = "en-lint-gate")]
        en_lint_gate: bool,
    },
    /// 建账（1.3.1；kind 仅 retranslate）
    Create {
        slug: String,
        #[arg(long)]
        kind: String,
        #[arg(long = "zh-doc")]
        zh_doc: Option<String>,
        /// 兼容位：Python `create --from` 解析后从未使用；保留参数名以免脚本迁移报错
        #[arg(long = "from")]
        from_task: Option<String>,
        #[arg(long = "translation-mode", default_value = "human")]
        translation_mode: String,
        #[arg(long = "pe-level", default_value = "full")]
        pe_level: String,
        #[arg(long = "pe-system", default_value = "")]
        pe_system: String,
        #[arg(long = "pe-disclosure", default_value = "")]
        pe_disclosure: String,
        /// 项目规格覆盖（ISO 11669:2024；与 Python `--spec-*` 同名同义）
        #[arg(long = "spec-audience")]
        spec_audience: Option<String>,
        #[arg(long = "spec-purpose")]
        spec_purpose: Option<String>,
        #[arg(long = "spec-register")]
        spec_register: Option<String>,
        #[arg(long = "spec-basis")]
        spec_basis: Option<String>,
        #[arg(long = "spec-delivery")]
        spec_delivery: Option<String>,
        #[arg(long = "spec-qa")]
        spec_qa: Option<String>,
        #[arg(long = "spec-content-type")]
        spec_content_type: Option<String>,
        #[arg(long = "spec-subject-field")]
        spec_subject_field: Option<String>,
        #[arg(long = "spec-pe-level")]
        spec_pe_level: Option<String>,
        #[arg(long = "spec-risk-level")]
        spec_risk_level: Option<String>,
        #[arg(long = "spec-confidentiality")]
        spec_confidentiality: Option<String>,
        #[arg(long = "spec-qualifications")]
        spec_qualifications: Option<String>,
    },
    /// task_plan 只读决策面（ORDER／STEPS／expected_prev）
    Plan,
    /// 状态推进（ORDER／STEPS 由 pipeline＋naming 派生）
    Advance {
        slug: String,
        #[arg(long)]
        step: String,
        #[arg(long, default_value = "?")]
        actor: String,
        #[arg(long)]
        evidence: String,
        #[arg(long)]
        unblock: bool,
        #[arg(long, default_value = "")]
        mandate: String,
    },
    /// 调度侧阻塞登记
    Block {
        slug: String,
        #[arg(long)]
        reason: String,
    },
    /// 受控状态回退（ADR-0043／0063）
    RevertState {
        slug: String,
        #[arg(long)]
        to: String,
        #[arg(long)]
        reason: String,
        #[arg(long, default_value = "?")]
        actor: String,
    },
    /// 存量源审计补课（ADR-0052）
    SourceAudit {
        slug: String,
        #[arg(long, default_value = "?")]
        actor: String,
        #[arg(long)]
        evidence: String,
    },
    /// 审校能力记录（ISO 17100）
    Competence {
        slug: String,
        #[arg(long)]
        actor: String,
        #[arg(long)]
        qualification: String,
        #[arg(long)]
        experience: String,
        #[arg(long)]
        domain: String,
        #[arg(long)]
        training: String,
    },
    /// 强制集存量回补（ADR-0075；073-A2.9）
    Backfill {
        #[arg(long)]
        all: bool,
        #[arg(long)]
        slugs: Vec<String>,
        #[arg(long, default_value_t = 0)]
        limit: usize,
        #[arg(long)]
        apply: bool,
        #[arg(long)]
        recheck: bool,
        #[arg(long, default_value_t = 6)]
        jobs: usize,
    },
}

#[derive(Debug, Subcommand)]
pub enum CheckCommand {
    DocSize {
        paths: Vec<String>,
    },
    DocShape,
    Images {
        #[arg(long)]
        gate: bool,
        #[arg(long)]
        out: Option<String>,
    },
    Junk,
    Layout,
    Quotes,
    Stages,
    Standards,
    StandardsTable {
        #[arg(long)]
        check: bool,
        #[arg(long)]
        write: bool,
    },
    /// 标准状态监测表校验（T176）
    StandardMonitor,
    /// 格式闭合检查（ex-05；T166／T281）
    FormatClosure {
        #[arg(num_args = 1..)]
        paths: Vec<String>,
    },
    /// en 侧 lint 门（073-A2.2b／A2.3b；ADR-0121／0122）
    EnLint {
        #[arg(num_args = 1..)]
        paths: Vec<String>,
        /// 缺失本地链接也判红（默认只报告）
        #[arg(long)]
        strict: bool,
    },
    Catalog,
    /// Q 台账与 TBX 双登记（073-F3）
    CitationOverlap,
    Pairs {
        #[arg(long)]
        all: bool,
        #[arg(long)]
        gate: bool,
        paths: Vec<String>,
    },
    Summary {
        /// 只以 H1 一致性定退出码（CI 用）
        #[arg(long)]
        headers: bool,
        /// 按 SUMMARY 条目文字同步 H1（本地用，写回后复算残差）
        #[arg(long = "sync-headers")]
        sync_headers: bool,
    },
    Taskfile {
        #[arg(long)]
        strict: bool,
    },
    Fidelity {
        #[arg(long)]
        slug: Option<String>,
        #[arg(long)]
        letter: Option<String>,
        #[arg(long)]
        limit: Option<usize>,
        #[arg(long)]
        deep: bool,
        #[arg(long)]
        gate: bool,
        #[arg(long, hide = true)]
        dump: bool,
    },
    Style {
        #[arg(long)]
        connector_scan: bool,
        paths: Vec<String>,
    },
    Academic {
        #[arg(long, num_args = 1..)]
        docs: Option<Vec<String>>,
        #[arg(long)]
        strict: bool,
    },
    MathZh {
        #[arg(long)]
        strict: bool,
        paths: Vec<String>,
    },
    /// 数学保真门禁（公式逐字、占位符、$ 配对）
    Math {
        slugs: Vec<String>,
    },
    /// 候选池术语性门禁（I1 无回归／I2 可追溯；T068 自 check_term_pool.py 迁移）
    TermPool {
        #[arg(long)]
        pool: Option<String>,
        #[arg(long)]
        manifest: Option<String>,
    },
    /// 锚点零命中率门禁（073-A1.9；默认阈值 2.0%）
    TermAnchor {
        #[arg(long)]
        threshold: Option<f64>,
    },
    /// 反欧化语言质量预检（告警级；`--strict` 升硬；T068 自 check_prose.py 迁移）
    Prose {
        #[arg(num_args = 1..)]
        paths: Vec<String>,
        #[arg(long)]
        strict: bool,
    },
    /// 表格与图片预检（告警级；`--gate` 只升硬客观项；T068 自 check_tables_images.py 迁移）
    TablesImages {
        /// 扫 en 镜像（只查列数与图片解析）
        #[arg(long)]
        yuanwen: bool,
        /// 出表格/图片词条并集清单（020 台账）
        #[arg(long)]
        corpus: Option<String>,
        #[arg(long)]
        gate: bool,
    },
    /// 外部链接公网护栏（SSRF；默认只校验，`--fetch` 实际发起请求）
    NetGuard {
        urls: Vec<String>,
        /// 发起 HEAD 请求（405 降级 GET），重定向逐跳复核
        #[arg(long)]
        fetch: bool,
    },
    Mulu,
    /// 渲染残留物扫描（裸 `**`／`[^`／`](`／`@@M`）
    RenderArtifacts {
        /// dist 目录（默认 .vitepress/dist）
        #[arg(long)]
        dir: Option<String>,
    },
    /// 生成／校验 en/SUMMARY-en.md
    GenEnSummary {
        #[arg(long)]
        check: bool,
        #[arg(long)]
        verbose: bool,
        #[arg(long = "no-groups")]
        no_groups: bool,
        /// 源 SUMMARY（默认 zh/SUMMARY.md）
        #[arg(long)]
        summary: Option<String>,
        /// 输出（默认 en/SUMMARY-en.md）
        #[arg(long)]
        out: Option<String>,
    },
    /// 原始物分歧账核验（ADR-0045/0062）
    Divergence {
        /// 加核 base_commit/base_snapshot 的原始字节
        #[arg(long)]
        deep: bool,
        #[command(subcommand)]
        command: Option<DivergenceCommand>,
    },
    /// 补丁池离线校验
    EnPatches {
        #[arg(long)]
        strict: bool,
        #[arg(long = "no-git-check")]
        no_git_check: bool,
        #[arg(long = "no-public")]
        no_public: bool,
        #[arg(long)]
        slug: Option<String>,
        #[arg(long)]
        dir: Option<String>,
    },
    /// EN 互转漂移对比（只读报告）
    RoundtripDrift {
        #[arg(long)]
        fresh: String,
        #[arg(long)]
        baseline: String,
        #[arg(long)]
        divergence: Option<String>,
        #[arg(long, default_value = "")]
        fidelity: String,
        #[arg(long)]
        page: Option<String>,
        #[arg(long = "page-baseline")]
        page_baseline: Option<String>,
        #[arg(long = "json-out")]
        json_out: Option<String>,
        #[arg(long)]
        md: Option<String>,
        #[arg(long)]
        quiet: bool,
    },
    TermConcepts {
        #[arg(long)]
        registry: Option<String>,
        #[arg(long)]
        concepts: Option<String>,
        #[arg(long, default_value = "2026-12-01")]
        since: String,
        #[arg(long)]
        strict: bool,
    },
    Terms {
        #[arg(long)]
        registry: Option<String>,
        #[arg(long)]
        registry2: Option<String>,
        /// 定点核销：登记册“首现”驱动的正文核对（仅告警，恒 0）
        #[arg(long)]
        docs: Vec<String>,
        /// 定点核销判读台账（JSON，可选）
        #[arg(long)]
        ledger: Option<String>,
        /// 测试注入：审定配对索引路径
        #[arg(long = "pair-index")]
        pair_index: Option<String>,
        /// 测试注入：标准库配对索引路径
        #[arg(long = "std-index")]
        std_index: Option<String>,
        /// 台账闭合校验（D 类／三出口／证据／凭证／复核人）
        #[arg(long = "check-ledger")]
        check_ledger: Option<String>,
    },
    /// 流程 v2 校验；`--score findings.json` 按 ISO 5060 评分卡计分
    V2 {
        #[arg(long)]
        score: Option<String>,
    },
    EnSource {
        #[arg(long)]
        all: bool,
        /// 外链活体检查（HEAD，405 降级 GET；逐跳公网护栏）
        #[arg(long)]
        net: bool,
        /// 忽略缓存重检
        #[arg(long = "net-refresh")]
        net_refresh: bool,
        slugs: Vec<String>,
    },
    EnIntegrity {
        #[arg(long)]
        all: bool,
        slugs: Vec<String>,
    },
    CatalogNetwork {
        #[arg(long)]
        gate: bool,
    },
}

#[derive(Debug, Subcommand)]
pub enum AuditCommand {
    Cite {
        paths: Vec<String>,
        #[arg(long)]
        all: bool,
        #[arg(long)]
        init: bool,
        #[arg(long)]
        gate: bool,
        #[arg(long)]
        check_hash: bool,
        #[arg(long)]
        out: Option<String>,
    },
    Grammar {
        paths: Vec<String>,
        #[arg(long)]
        all: bool,
        #[arg(long)]
        init: bool,
        #[arg(long)]
        gate: bool,
        #[arg(long)]
        out: Option<String>,
    },
    Measure {
        paths: Vec<String>,
        #[arg(long)]
        all: bool,
        #[arg(long)]
        init: bool,
        #[arg(long)]
        gate: bool,
        #[arg(long)]
        out: Option<String>,
    },
    Punct {
        paths: Vec<String>,
        #[arg(long)]
        all: bool,
        #[arg(long)]
        init: bool,
        #[arg(long)]
        gate: bool,
        #[arg(long)]
        out: Option<String>,
    },
    Logic {
        paths: Vec<String>,
        #[arg(long)]
        all: bool,
        #[arg(long)]
        init: bool,
        #[arg(long)]
        gate: bool,
        #[arg(long, default_value_t = 30)]
        limit: usize,
        #[arg(long)]
        out: Option<String>,
    },
    Register {
        paths: Vec<String>,
        #[arg(long)]
        all: bool,
        #[arg(long)]
        init: bool,
        #[arg(long)]
        gate: bool,
        #[arg(long)]
        out: Option<String>,
    },
    /// 基线完整性审计（宪法门 I；ADR-0045）
    Baseline { slugs: Vec<String> },
    /// 参考文献结构盘点与中文文献定位（T068 自 biblio_audit.py 迁移）
    Biblio {
        slugs: Vec<String>,
        #[arg(long)]
        all: bool,
    },
}

fn audit_paths(all: bool, paths: &[String]) -> Option<Vec<String>> {
    if all {
        None
    } else if paths.is_empty() {
        Some(Vec::new())
    } else {
        Some(paths.to_vec())
    }
}

#[derive(Debug, Subcommand)]
pub enum FetchCommand {
    Entry {
        slugs: Vec<String>,
        #[arg(long)]
        force: bool,
        #[arg(long)]
        archive_edition: Option<String>,
        #[arg(long)]
        parse_only: Option<String>,
    },
    Catalog {
        #[arg(long)]
        parse_only: Option<String>,
        #[arg(long)]
        snapshot_only: bool,
    },
    Audit {
        slugs: Vec<String>,
        #[arg(long)]
        all: bool,
        #[arg(long)]
        no_fix: bool,
    },
    Drift {
        #[arg(long)]
        latest: bool,
        #[arg(long)]
        fetched: Option<String>,
        #[arg(long)]
        assembly: bool,
        /// 裸报告 JSON 输出路径（非信封）
        #[arg(long = "json-out")]
        json_out: Option<String>,
        /// 报告 Markdown 输出路径
        #[arg(long)]
        md: Option<String>,
    },
}

#[derive(Debug, Subcommand)]
pub enum AssembleCommand {
    /// B3.1 往返不动点判官（reassemble.py --all）
    Roundtrip {
        /// 词条 slug（缺省 15 件校准集）
        slugs: Vec<String>,
        /// 全库
        #[arg(long)]
        all: bool,
        /// 负向证伪（篡改 leucippus 一段必须破坏不动点）
        #[arg(long)]
        selftest: bool,
        /// 结果 JSON 路径（缺省 specs/053-en-template-audit/results/assembly-trial.json）
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// B3.2 页面级判定（page_assemble.py）
    Page {
        slugs: Vec<String>,
        /// 全库
        #[arg(long)]
        all: bool,
        /// 抽取/更新补集池
        #[arg(long)]
        build: bool,
        /// --build 时不落盘
        #[arg(long)]
        dry: bool,
        /// 结果 JSON 路径（缺省 specs/053-en-template-audit/results/page-scan.json）
        #[arg(long)]
        out: Option<PathBuf>,
    },
}

pub fn run(command: Command, root: &Path) -> Envelope {
    match command {
        Command::Selftest => selftest(),
        Command::Assemble { command } => match command {
            AssembleCommand::Roundtrip {
                slugs,
                all,
                selftest,
                out,
            } => assembly::cli::roundtrip(root, &slugs, all, selftest, out.as_deref()),
            AssembleCommand::Page {
                slugs,
                all,
                build,
                dry,
                out,
            } => assembly::cli::page(root, &slugs, all, build, dry, out.as_deref()),
        },
        Command::Task { command } => {
            let ctx = task::Ctx::new(root);
            // 1.3 门（073-A2.5b）：reopen 仅上游同步分支复检 en 件。
            let (reopen_en_slug, reopen_gate) = match &command {
                TaskCommand::Reopen {
                    slug,
                    upstream_sync: true,
                    en_lint_gate,
                    ..
                } => (Some(slug.clone()), *en_lint_gate),
                _ => (None, false),
            };
            let mut out = match command {
                TaskCommand::Show { slug } => task::show(&ctx, &slug),
                TaskCommand::Plan => task::plan(&ctx),
                TaskCommand::Create {
                    slug,
                    kind,
                    zh_doc,
                    from_task,
                    translation_mode,
                    pe_level,
                    pe_system,
                    pe_disclosure,
                    spec_audience,
                    spec_purpose,
                    spec_register,
                    spec_basis,
                    spec_delivery,
                    spec_qa,
                    spec_content_type,
                    spec_subject_field,
                    spec_pe_level,
                    spec_risk_level,
                    spec_confidentiality,
                    spec_qualifications,
                } => {
                    // Python `create --from` 为死参数（传给 change_file 后从未使用），
                    // 这里只接受参数名以保证命令面兼容，不改变任务内容。
                    let _ = from_task;
                    let mut overrides = serde_json::Map::new();
                    for (key, value) in [
                        ("audience", spec_audience),
                        ("purpose", spec_purpose),
                        ("register", spec_register),
                        ("terminology_basis", spec_basis),
                        ("delivery", spec_delivery),
                        ("qa_level", spec_qa),
                        ("content_type", spec_content_type),
                        ("subject_field", spec_subject_field),
                        ("pe_level", spec_pe_level),
                        ("risk_level", spec_risk_level),
                        ("confidentiality", spec_confidentiality),
                        ("qualifications", spec_qualifications),
                    ] {
                        if let Some(text) = value {
                            overrides.insert(key.to_string(), serde_json::Value::String(text));
                        }
                    }
                    task::create(
                        &ctx,
                        &slug,
                        &kind,
                        zh_doc.as_deref(),
                        &translation_mode,
                        &pe_level,
                        &pe_system,
                        &pe_disclosure,
                        &overrides,
                    )
                }
                TaskCommand::Clear { slug } => task::clear(&ctx, &slug),
                TaskCommand::Reopen {
                    slug,
                    reason,
                    actor,
                    upstream_sync,
                    ..
                } => task::reopen(&ctx, &slug, &reason, &actor, upstream_sync),
                TaskCommand::Advance {
                    slug,
                    step,
                    actor,
                    evidence,
                    unblock,
                    mandate,
                } => task::advance(&ctx, &slug, &step, &actor, &evidence, unblock, &mandate),
                TaskCommand::Block { slug, reason } => task::block(&ctx, &slug, &reason),
                TaskCommand::RevertState {
                    slug,
                    to,
                    reason,
                    actor,
                } => task::revert_state(&ctx, &slug, &to, &reason, &actor),
                TaskCommand::SourceAudit { slug, actor, evidence } => {
                    task::source_audit(&ctx, &slug, &actor, &evidence)
                }
                TaskCommand::Competence {
                    slug,
                    actor,
                    qualification,
                    experience,
                    domain,
                    training,
                } => task::competence(&ctx, &slug, &actor, &qualification, &experience, &domain, &training),
                TaskCommand::Backfill {
                    all,
                    slugs,
                    limit,
                    apply,
                    recheck,
                    jobs,
                } => {
                    return backfill::run(root, all, &slugs, limit, apply, recheck, jobs);
                }
            };
            // 1.3 门：默认只报告；`--en-lint-gate` 且红 → 退出码 3（Precondition 档）。
            let mut gate_failed = false;
            if let (Some(slug), Ok(v)) = (reopen_en_slug, out.as_mut())
                && let Some(obj) = v.as_object_mut()
            {
                let gate = crate::checks::en_lint::lint_slugs(root, &[slug], reopen_gate);
                gate_failed = reopen_gate && gate.get("status").and_then(|x| x.as_str()) == Some("fail");
                obj.insert("en_gate".to_string(), gate);
            }
            match out {
                Ok(_) if gate_failed => Envelope::new("task", 3)
                    .with_errors(vec![Diagnostic::error("E_EN_LINT", "en lint 未通过（--en-lint-gate）")]),
                Ok(v) => Envelope::new("task", EXIT_OK).with_data(v),
                Err(e) => {
                    Envelope::new("task", e.exit_code()).with_errors(vec![Diagnostic::error("E_TASK", e.message)])
                }
            }
        }
        Command::Stage { slug, all, node } => stage_of::run(root, slug.as_deref(), all, node.as_deref()),
        Command::Progress { out } => progress::run(root, out.as_deref()),
        Command::Campaign { command } => campaign::run(root, command),
        Command::QaSample {
            doc,
            min_ratio,
            min_segments,
        } => qa_sample::run(root, &doc, min_ratio, min_segments),
        Command::Qchain { paths, all, gate, out } => qchain::run(root, &paths, all, gate, out.as_deref()),
        Command::MechAudit {
            slugs,
            since,
            marker,
            out,
        } => mech_audit::run(root, &slugs, &since, &marker, out.as_deref()),
        Command::DriftScan {
            limit,
            only,
            channels,
            report,
        } => drift_scan::run(root, limit, only.as_deref(), channels, report),
        Command::Compare {
            slugs,
            html,
            bundle,
            en_lint_gate,
        } => compare::run(root, &slugs, html.as_deref(), bundle.as_deref(), en_lint_gate),
        Command::DetectUpdates {
            new_html,
            feed,
            months,
            archinfo,
            archinfo_max,
            only,
            out,
            md,
            verify_web,
            no_write,
            en_lint_gate,
            quiet,
        } => detect_updates::run(
            root,
            new_html.as_deref(),
            feed.as_deref(),
            months,
            archinfo,
            archinfo_max,
            only.as_deref(),
            out.as_deref(),
            md.as_deref(),
            verify_web,
            no_write,
            en_lint_gate,
            quiet,
        ),
        Command::Journal { command } => match command {
            JournalCommand::View => journal_view::run(root),
            JournalCommand::Replay => replay_state::run(root),
            JournalCommand::Migrate { go, report } => journal_migrate::run(root, go, report.as_deref()),
        },
        Command::Specs { command } => match command {
            SpecsCommand::Index { check } => specs_index::index(root, check),
        },
        Command::Catalog { command } => match command {
            CatalogCommand::Snapshot { snap, write } => catalog_snapshot::snapshot(root, snap.as_deref(), write),
            CatalogCommand::Bundle { write, check, slug } => catalog_bundle::run(root, write, check, &slug),
            CatalogCommand::Rebuild {
                snap,
                build,
                build_account,
                out,
                skeleton_out,
                residual_out,
            } => {
                if build {
                    rebuild_catalog::build(root, snap.as_deref(), skeleton_out.as_deref(), residual_out.as_deref())
                } else if build_account {
                    rebuild_catalog::build_catalog_ledger(root, snap.as_deref(), out.as_deref())
                } else {
                    rebuild_catalog::check(root, snap.as_deref())
                }
            }
            CatalogCommand::SummaryReport => summary_sync::report(root),
            CatalogCommand::SummaryAdd {
                slug,
                title_zh,
                file,
                en_lint_gate,
            } => summary_sync::apply_add(root, &slug, &title_zh, file.as_deref(), en_lint_gate),
            CatalogCommand::SummaryRemove { slug, yes } => summary_sync::apply_remove(root, &slug, yes),
            CatalogCommand::SummaryRename { slug, new_slug, yes } => {
                summary_sync::apply_rename(root, &slug, &new_slug, yes)
            }
            CatalogCommand::MuLuSDedupe => summary_sync::mu_lu_s_dedupe(root),
            CatalogCommand::MigratePlan => summary_sync::migrate_plan(root),
        },
        Command::Convert { command } => match command {
            ConvertCommand::Extract { slugs, to } => convert_extract::extract(root, &slugs, to.as_deref()),
            ConvertCommand::Blocks { slug } => yuanwen::blocks(root, &slug),
            ConvertCommand::Inline { slug, index } => yuanwen::inline_block(root, &slug, index),
            ConvertCommand::InlineAll { slug } => yuanwen::inline_all(root, &slug),
            ConvertCommand::Render { slug } => yuanwen::render_slug(root, &slug),
            ConvertCommand::Notes { slug } => yuanwen::notes_slug(root, &slug),
            ConvertCommand::Citations { slug } => yuanwen::citations_slug(root, &slug),
            ConvertCommand::Entry { slug, write, normalize } => yuanwen::entry_slug(root, &slug, write, normalize),
            ConvertCommand::All { write, normalize, from } => {
                yuanwen::convert_all(root, write, normalize, from.as_deref())
            }
            ConvertCommand::CheckAll { normalize } => yuanwen::check_all(root, normalize),
            ConvertCommand::Summary { write } => yuanwen::write_summary(root, write),
        },
        Command::Termbase { command } => termbase::run(root, command),
        Command::Merkle { command } => match command {
            merkle::MerkleCommand::Build { dir, form, out } => merkle::build(root, &dir, &form, out.as_deref()),
            merkle::MerkleCommand::Verify { manifest } => merkle::verify(root, &manifest),
        },
        Command::Registry { command } => match command {
            RegistryCommand::Azsort {
                paths,
                apply,
                allow_dirty,
            } => registry_azsort::run(root, &paths, apply, allow_dirty),
            RegistryCommand::PairIndex { out, std_out } => {
                term_pairing::run_build(root, out.as_deref(), std_out.as_deref())
            }
        },
        Command::Check {
            all,
            full,
            list_gates,
            command,
        } => {
            if list_gates {
                return checks::all::list_gates();
            }
            match (all, command) {
                (true, None) => checks::all::run(root, full),
                (true, Some(_)) => Envelope::new("check", EXIT_INPUT_MISSING)
                    .with_errors(vec![Diagnostic::error("E_CONFLICT", "--all 与具体子命令不可同时使用")]),
                (false, None) => Envelope::new("check", EXIT_INPUT_MISSING)
                    .with_errors(vec![Diagnostic::error("E_NO_COMMAND", "缺少子命令；全量用 --all")]),
                (false, Some(command)) => match command {
                    CheckCommand::DocSize { .. } => checks::doc_size::run(root),
                    CheckCommand::DocShape => checks::doc_shape::run(root),
                    CheckCommand::Images { gate, out } => checks::images::run(root, gate, out.as_deref()),
                    CheckCommand::Junk => checks::junk::run(root),
                    CheckCommand::Layout => checks::layout::run(root),
                    CheckCommand::Quotes => checks::quotes::run(root),
                    CheckCommand::Stages => checks::stages::run(root),
                    CheckCommand::Standards => checks::standards::run(root),
                    CheckCommand::StandardsTable { check, write } => {
                        let _ = check;
                        checks::standards_table::run(root, write)
                    }
                    CheckCommand::StandardMonitor => checks::standard_monitor::run(root),
                    CheckCommand::FormatClosure { paths } => checks::format_closure::run(root, &paths),
                    CheckCommand::EnLint { paths, strict } => checks::en_lint::run(root, &paths, strict),
                    CheckCommand::Catalog => checks::catalog::run(root),
                    CheckCommand::Pairs { all, gate, paths } => checks::pairs::run(root, all, gate, &paths),
                    CheckCommand::CitationOverlap => checks::citation_overlap::run(root),
                    CheckCommand::Summary { headers, sync_headers } => {
                        checks::summary::run_opts(root, sync_headers, headers)
                    }
                    CheckCommand::Taskfile { strict } => checks::taskfile::run(root, strict),
                    CheckCommand::Fidelity {
                        slug,
                        letter,
                        limit,
                        deep,
                        gate,
                        dump,
                    } => checks::fidelity::run(root, slug.as_deref(), letter.as_deref(), limit, deep, gate, dump),
                    CheckCommand::Style { connector_scan, paths } => checks::style::run(root, &paths, connector_scan),
                    CheckCommand::Academic { docs, strict } => checks::academic::run(root, docs.as_deref(), strict),
                    CheckCommand::MathZh { strict, paths } => checks::math_zh::run(root, &paths, strict),
                    CheckCommand::Math { slugs } => checks::math::run(root, &slugs),
                    CheckCommand::TermPool { pool, manifest } => {
                        checks::term_pool::run(root, pool.as_deref(), manifest.as_deref())
                    }
                    CheckCommand::TermAnchor { threshold } => checks::term_anchor::run(root, threshold.unwrap_or(2.0)),
                    CheckCommand::Prose { paths, strict } => checks::prose::run(root, &paths, strict),
                    CheckCommand::TablesImages { yuanwen, corpus, gate } => {
                        checks::tables_images::run(root, yuanwen, corpus.as_deref(), gate)
                    }
                    CheckCommand::NetGuard { urls, fetch } => checks::net_guard::run(root, &urls, fetch),
                    CheckCommand::Mulu => checks::mulu::run(root),
                    CheckCommand::RenderArtifacts { dir } => {
                        let (data, has) = checks::render_artifacts::scan(root, dir.as_deref());
                        let code = if has { EXIT_VIOLATION } else { EXIT_OK };
                        Envelope::new("check.render-artifacts", code).with_data(data)
                    }
                    CheckCommand::GenEnSummary {
                        check,
                        verbose,
                        no_groups,
                        summary,
                        out,
                    } => {
                        checks::gen_en_summary::run(root, summary.as_deref(), out.as_deref(), check, verbose, no_groups)
                    }
                    CheckCommand::Divergence { deep, command } => match command {
                        None => {
                            let (data, failures) = checks::divergence::verify(root, deep);
                            let code = if failures > 0 { EXIT_VIOLATION } else { EXIT_OK };
                            Envelope::new("check.divergence", code).with_data(data)
                        }
                        Some(DivergenceCommand::List) => checks::divergence::list(root),
                        Some(DivergenceCommand::Register { paths, commit, reason }) => {
                            checks::divergence::register(root, &paths, commit.as_deref(), reason.as_deref())
                        }
                        Some(DivergenceCommand::Unregister { path, reason }) => {
                            checks::divergence::unregister(root, &path, reason.as_deref())
                        }
                        Some(DivergenceCommand::Carry { path, new, merged }) => {
                            checks::divergence::carry(root, &path, &new, merged.as_deref())
                        }
                    },
                    CheckCommand::EnPatches {
                        strict,
                        no_git_check,
                        no_public,
                        slug,
                        dir,
                    } => crate::yuanwen::patches::check(
                        root,
                        dir.as_deref(),
                        slug.as_deref(),
                        strict,
                        !no_git_check,
                        no_public,
                    ),
                    CheckCommand::TermConcepts {
                        registry,
                        concepts,
                        since,
                        strict,
                    } => checks::term_concepts::run(root, registry.as_deref(), concepts.as_deref(), &since, strict),
                    CheckCommand::Terms {
                        registry,
                        registry2,
                        docs,
                        ledger,
                        pair_index,
                        std_index,
                        check_ledger,
                    } => {
                        if let Some(path) = check_ledger {
                            checks::terms::check_ledger(root, &path)
                        } else {
                            checks::terms::run_opts(
                                root,
                                &checks::terms::Options {
                                    registry: registry.as_deref(),
                                    registry2: registry2.as_deref(),
                                    docs: &docs,
                                    ledger: ledger.as_deref(),
                                    pair_index: pair_index.as_deref(),
                                    std_index: std_index.as_deref(),
                                },
                            )
                        }
                    }
                    CheckCommand::V2 { score } => match score {
                        Some(p) => checks::v2::score_file(root, &p),
                        None => checks::v2::run(root),
                    },
                    CheckCommand::EnSource {
                        all,
                        net,
                        net_refresh,
                        slugs,
                    } => checks::en_source::run(root, all, net, net_refresh, &slugs),
                    CheckCommand::EnIntegrity { all, slugs } => checks::en_integrity::run(root, all, &slugs),
                    CheckCommand::RoundtripDrift {
                        fresh,
                        baseline,
                        divergence,
                        fidelity,
                        page,
                        page_baseline,
                        json_out,
                        md,
                        quiet,
                    } => match checks::roundtrip_drift::run(
                        &fresh,
                        &baseline,
                        divergence.as_deref(),
                        &fidelity,
                        page.as_deref(),
                        page_baseline.as_deref(),
                        json_out.as_deref(),
                        md.as_deref(),
                        quiet,
                    ) {
                        Ok(v) => Envelope::new("check.roundtrip-drift", EXIT_OK).with_data(v),
                        Err(e) => Envelope::new("check.roundtrip-drift", EXIT_DATA_ERROR)
                            .with_errors(vec![Diagnostic::error("E_INPUT", e)]),
                    },
                    CheckCommand::CatalogNetwork { gate } => checks::catalog_network::run(root, gate),
                },
            }
        }
        Command::Fetch {
            only,
            config,
            all,
            dry_run,
            limit,
            resume,
            no_convert,
            command,
        } => match command {
            Some(FetchCommand::Entry {
                parse_only: Some(path), ..
            }) => fetch::parse_entry_file(root, &path),
            Some(FetchCommand::Entry {
                slugs,
                force,
                archive_edition,
                parse_only: None,
            }) => fetch::entry::fetch_slugs(root, &slugs, force, archive_edition.as_deref()),
            Some(FetchCommand::Catalog {
                parse_only: Some(path), ..
            }) => fetch::parse_catalog_file(root, &path),
            Some(FetchCommand::Catalog {
                parse_only: None,
                snapshot_only,
            }) => fetch::fetch_catalog_live(root, snapshot_only),
            Some(FetchCommand::Audit { slugs, all, no_fix }) => fetch::fetch_audit(root, &slugs, all, no_fix),
            Some(FetchCommand::Drift {
                latest,
                fetched,
                assembly,
                json_out,
                md,
            }) => fetch::catalog_drift(
                root,
                latest,
                fetched.as_deref(),
                assembly,
                json_out.as_deref(),
                md.as_deref(),
            ),
            None => fetch::fetch_all(
                root,
                only.as_deref(),
                config.as_deref(),
                all,
                dry_run,
                limit,
                resume,
                no_convert,
            ),
        },
        Command::Clean {
            check,
            strict,
            go,
            cache,
            include_target,
            include_mimosa,
            include_state,
            include_script,
            include_site,
        } => {
            if cache {
                checks::clean::run_cache(
                    root,
                    go,
                    include_target,
                    include_mimosa,
                    include_state,
                    include_script,
                    include_site,
                )
            } else {
                checks::clean::run(root, check, strict, go)
            }
        }
        Command::Sync { command } => match command {
            SyncCommand::Pull => sync_guard::pull(root),
            SyncCommand::Status => sync_guard::status(root),
        },
        Command::Audit { axis, serial, command } => match (axis, command) {
            (Some(axis), None) => checks::audit_chain::run(root, &axis, serial),
            (Some(_), Some(_)) => Envelope::new("audit", EXIT_INPUT_MISSING)
                .with_errors(vec![Diagnostic::error("E_CONFLICT", "--axis 与子命令不可同时使用")]),
            (
                None,
                Some(AuditCommand::Grammar {
                    paths,
                    all,
                    init,
                    gate,
                    out,
                }),
            ) => checks::grammar::run(root, audit_paths(all, &paths).as_deref(), init, gate, out.as_deref()),
            (
                None,
                Some(AuditCommand::Cite {
                    paths,
                    all,
                    init,
                    gate,
                    check_hash,
                    out,
                }),
            ) => checks::cite::run(
                root,
                audit_paths(all, &paths).as_deref(),
                init,
                gate,
                check_hash,
                out.as_deref(),
            ),
            (
                None,
                Some(AuditCommand::Measure {
                    paths,
                    all,
                    init,
                    gate,
                    out,
                }),
            ) => checks::measure::run(root, audit_paths(all, &paths).as_deref(), init, gate, out.as_deref()),
            (
                None,
                Some(AuditCommand::Punct {
                    paths,
                    all,
                    init,
                    gate,
                    out,
                }),
            ) => checks::punct::run(root, audit_paths(all, &paths).as_deref(), init, gate, out.as_deref()),
            (
                None,
                Some(AuditCommand::Logic {
                    paths,
                    all,
                    init,
                    gate,
                    limit,
                    out,
                }),
            ) => checks::logic::run(
                root,
                audit_paths(all, &paths).as_deref(),
                init,
                gate,
                limit,
                out.as_deref(),
            ),
            (
                None,
                Some(AuditCommand::Register {
                    paths,
                    all,
                    init,
                    gate,
                    out,
                }),
            ) => checks::register::run(root, audit_paths(all, &paths).as_deref(), init, gate, out.as_deref()),
            (None, Some(AuditCommand::Baseline { slugs })) => checks::baseline_audit::run(root, &slugs),
            (None, Some(AuditCommand::Biblio { slugs, all })) => checks::biblio::run(root, &slugs, all),
            (None, None) => Envelope::new("audit", EXIT_INPUT_MISSING)
                .with_errors(vec![Diagnostic::error("E_NO_COMMAND", "缺少审计子命令或 --axis")]),
        },
        Command::Golden {
            case,
            all,
            list,
            check_map,
        } => golden::run(root, case.as_deref(), all, list, check_map),
    }
}

fn selftest() -> Envelope {
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(err) => {
            return Envelope::new("selftest", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_TOKIO", err.to_string())]);
        }
    };
    let tokio_value: u64 = runtime.block_on(async { tokio::spawn(async { 42_u64 }).await.unwrap_or(0) });

    let pool = match rayon::ThreadPoolBuilder::new().num_threads(2).build() {
        Ok(pool) => pool,
        Err(err) => {
            return Envelope::new("selftest", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_RAYON", err.to_string())]);
        }
    };
    let rayon_sum: u64 = pool.install(|| (1..=10_u64).sum());

    Envelope::new("selftest", EXIT_OK)
        .with_data(json!({"tokio": tokio_value, "rayon": rayon_sum}))
        .with_warnings(vec![Diagnostic::warn("W_SKELETON", "R2 骨架；判据迁移尚未开始")])
}

pub fn print_envelope(envelope: &Envelope, json_mode: bool, quiet: bool) {
    if !quiet {
        if json_mode {
            match serde_json::to_string_pretty(envelope) {
                Ok(text) => println!("{text}"),
                Err(err) => {
                    eprintln!("sep: 序列化失败：{err}");
                }
            }
            return;
        }
        if !envelope.data.is_null() {
            println!("{}", serde_json::to_string_pretty(&envelope.data).unwrap_or_default());
        }
    }
    for warning in &envelope.warnings {
        eprintln!("warning[{}]: {}", warning.code, warning.message);
    }
    for error in &envelope.errors {
        eprintln!("error[{}]: {}", error.code, error.message);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn warning_does_not_change_exit_code() {
        let env = Envelope::new("test", EXIT_OK).with_warnings(vec![Diagnostic::warn("W", "w")]);
        assert!(env.is_ok());
        assert_eq!(env.exit_code, EXIT_OK);
    }

    #[test]
    fn error_fails_even_with_zero_exit() {
        let env = Envelope::new("test", EXIT_OK).with_errors(vec![Diagnostic::error("E", "e")]);
        assert!(!env.is_ok());
    }

    #[test]
    fn selftest_starts_both_runtimes() {
        let env = selftest();
        assert_eq!(env.exit_code, EXIT_OK);
        assert_eq!(env.data["tokio"], 42);
        assert_eq!(env.data["rayon"], 55);
    }

    #[test]
    fn parse_selftest_tokens_does_not_overflow() {
        let cli = Cli::try_parse_from(["sep", "selftest", "--json"]).unwrap();
        assert!(matches!(cli.command, Command::Selftest));
    }

    #[test]
    fn fetch_without_catalog_is_input_missing() {
        let env = run(
            Command::Fetch {
                only: None,
                config: None,
                all: false,
                dry_run: false,
                limit: None,
                resume: false,
                no_convert: false,
                command: None,
            },
            Path::new("."),
        );
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        assert!(!env.is_ok());
    }

    #[test]
    fn check_without_subcommand_is_input_missing() {
        let env = run(
            Command::Check {
                all: false,
                full: false,
                list_gates: false,
                command: None,
            },
            Path::new("."),
        );
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
    }

    #[test]
    fn envelope_serializes_expected_keys() {
        let env = Envelope::new("selftest", EXIT_OK).with_data(json!({"a": 1}));
        let value: Value = serde_json::from_str(&serde_json::to_string(&env).unwrap()).unwrap();
        for key in ["tool", "command", "ok", "exit_code", "warnings", "errors", "data"] {
            assert!(value.get(key).is_some(), "缺键 {key}");
        }
    }
}

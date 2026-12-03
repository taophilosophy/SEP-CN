#![forbid(unsafe_code)]

use clap::Parser;
use sep_core::{Cli, print_envelope, run};
use std::process::ExitCode as StdExitCode;

fn main() -> StdExitCode {
    // 070 起命令树增大：golden 会在进程内二次 `Cli::try_parse_from`，clap 构建
    // 子命令树的栈需求超过 Windows 主线程默认 1 MB。统一给主线程 16 MB 栈。
    std::thread::Builder::new()
        .stack_size(16 * 1024 * 1024)
        .spawn(run_main)
        .expect("启动主线程失败")
        .join()
        .unwrap_or_else(|_| StdExitCode::from(1))
}

fn run_main() -> StdExitCode {
    let cli = Cli::parse();
    let envelope = run(cli.command, &cli.root);
    print_envelope(&envelope, cli.json, cli.quiet);
    StdExitCode::from(envelope.exit_code.clamp(0, 255) as u8)
}

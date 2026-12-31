#![forbid(unsafe_code)]

use clap::Parser;
use clap::error::ErrorKind;
use sep_core::{Cli, Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, Envelope, print_envelope, run};
use std::process::ExitCode as StdExitCode;

fn main() -> StdExitCode {
    // 070 起命令树增大：golden 会在进程内二次 `Cli::try_parse_from`，clap 构建
    // 子命令树的栈需求超过 Windows 主线程默认 1 MB。统一给主线程 16 MB 栈。
    let builder = std::thread::Builder::new().stack_size(16 * 1024 * 1024);
    // 089 SEP-038：线程启动失败与子线程 panic 均属进程级数据错误（exit 3），不再 panic 到 abort。
    match builder.spawn(run_main) {
        Ok(handle) => handle.join().unwrap_or(StdExitCode::from(EXIT_DATA_ERROR as u8)),
        Err(err) => {
            eprintln!("sep: 启动主线程失败：{err}");
            StdExitCode::from(EXIT_DATA_ERROR as u8)
        }
    }
}

fn run_main() -> StdExitCode {
    let argv: Vec<String> = std::env::args().collect();
    let json_mode = argv.iter().any(|a| a == "--json");
    // 089 SEP-038：`--json` 契约在非法参数下也要成立——捕获 clap 错误并输出标准 envelope。
    let cli = match Cli::try_parse_from(&argv) {
        Ok(cli) => cli,
        Err(err) => {
            let kind = err.kind();
            if matches!(kind, ErrorKind::DisplayHelp | ErrorKind::DisplayVersion) {
                let _ = err.print();
                return StdExitCode::SUCCESS;
            }
            if json_mode {
                let envelope = Envelope::new("cli", EXIT_INPUT_MISSING)
                    .with_errors(vec![Diagnostic::error("E_USAGE", err.to_string().trim().to_string())]);
                print_envelope(&envelope, true, false);
            } else {
                let _ = err.print();
            }
            return StdExitCode::from(EXIT_INPUT_MISSING as u8);
        }
    };
    let envelope = run(cli.command, &cli.root);
    print_envelope(&envelope, cli.json, cli.quiet);
    StdExitCode::from(envelope.exit_code.clamp(0, 255) as u8)
}

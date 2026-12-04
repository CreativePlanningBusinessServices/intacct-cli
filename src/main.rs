use std::process::ExitCode;

#[tokio::main]
async fn main() -> ExitCode {
    ExitCode::from(intacct_cli::cli::cli_main().await)
}

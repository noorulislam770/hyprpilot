use anyhow::Result;

fn main() -> Result<()> {
    let arg = std::env::args().nth(1);
    match arg.as_deref() {
        Some("--version") | Some("-V") => {
            println!(
                "hyprpilotd {} (build {})",
                hyprpilot::APP_VERSION,
                hyprpilot::daemon::BUILD_ID
            );
            return Ok(());
        }
        Some("--help") | Some("-h") => {
            println!("{}", hyprpilot::cli_help::daemon_help());
            return Ok(());
        }
        Some(unknown) => {
            anyhow::bail!(
                "unknown option: '{unknown}'\nRun 'hyprpilotd --help' to see available options."
            );
        }
        None => {}
    }
    hyprpilot::daemon::run_daemon()
}

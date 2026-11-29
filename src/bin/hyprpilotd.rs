use anyhow::Result;

fn main() -> Result<()> {
    let arg = std::env::args().nth(1);
    if matches!(arg.as_deref(), Some("--version") | Some("-V")) {
        println!(
            "hyprpilotd {} (build {})",
            hyprpilot::APP_VERSION,
            hyprpilot::daemon::BUILD_ID
        );
        return Ok(());
    }
    hyprpilot::daemon::run_daemon()
}

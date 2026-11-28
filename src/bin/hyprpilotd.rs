use anyhow::Result;

fn main() -> Result<()> {
    hyprpilot::daemon::run_daemon()
}

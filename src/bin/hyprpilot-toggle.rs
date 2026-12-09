use anyhow::Result;

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{}", hyprpilot::cli_help::toggle_help());
        return Ok(());
    }
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("hyprpilot-toggle {}", hyprpilot::APP_VERSION);
        return Ok(());
    }
    let mut is_tui = false;
    for arg in &args {
        match arg.as_str() {
            "--tui" => is_tui = true,
            unknown => {
                anyhow::bail!(
                    "unknown option: '{unknown}'\nRun 'hyprpilot-toggle --help' to see available options."
                );
            }
        }
    }
    if is_tui {
        hyprpilot::hyprland::toggle_tui_or_launch()
    } else {
        hyprpilot::hyprland::toggle_or_launch()
    }
}

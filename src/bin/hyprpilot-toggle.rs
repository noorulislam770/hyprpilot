use anyhow::Result;

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("hyprpilot-toggle {}", hyprpilot::APP_VERSION);
        return Ok(());
    }
    let is_tui = args.iter().any(|a| a == "--tui");
    if is_tui {
        hyprpilot::hyprland::toggle_tui_or_launch()
    } else {
        hyprpilot::hyprland::toggle_or_launch()
    }
}

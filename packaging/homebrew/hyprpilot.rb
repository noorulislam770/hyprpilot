class Hyprpilot < Formula
  desc "Lightweight AI assistant (GTK4 GUI + Ratatui TUI + shared daemon)"
  homepage "https://github.com/noorulislam770/hyprpilot"
  version "0.20.0"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/noorulislam770/hyprpilot/releases/download/v0.20.0/hyprpilot-v0.20.0-macos-aarch64.tar.gz"
      sha256 "SKIP"
    end
  end

  depends_on "gtk4"
  depends_on "libadwaita"
  depends_on "poppler" => :recommended

  def install
    bin.install "hyprpilot", "hyprpilot-tui", "hyprpilot-toggle", "hyprpilotd"
    doc.install "README.md", "CHANGELOG.md", "GETTING_STARTED.html", "GETTING_STARTED.txt"
  end

  test do
    assert_match "0.20.0", shell_output("#{bin}/hyprpilot-tui --version")
  end
end

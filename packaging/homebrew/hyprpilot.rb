class Hyprpilot < Formula
  desc "Lightweight AI assistant (GTK4 GUI + Ratatui TUI + shared daemon)"
  homepage "https://github.com/noorulislam770/hyprpilot"
  version "0.31.0"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/noorulislam770/hyprpilot/releases/download/v0.31.0/hyprpilot-v0.31.0-macos-aarch64.tar.gz"
      sha256 "95f5375eff79180c28f9803462cba9d257ec7a42ce32db2d45ec3cefa229183f"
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
    assert_match "0.31.0", shell_output("#{bin}/hyprpilot-tui --version")
  end
end

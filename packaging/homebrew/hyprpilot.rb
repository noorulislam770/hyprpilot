class Hyprpilot < Formula
  desc "Lightweight AI assistant (GTK4 GUI + Ratatui TUI + shared daemon)"
  homepage "https://github.com/noorulislam770/hyprpilot"
  version "0.29.1"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/noorulislam770/hyprpilot/releases/download/v0.29.1/hyprpilot-v0.29.1-macos-aarch64.tar.gz"
      sha256 "60a3f85dedf972909ac2876cd268ceb843e6111bbf9873b9b1128bb98ade4183"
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
    assert_match "0.29.1", shell_output("#{bin}/hyprpilot-tui --version")
  end
end

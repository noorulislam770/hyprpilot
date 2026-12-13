class Hyprpilot < Formula
  desc "Lightweight AI assistant (GTK4 GUI + Ratatui TUI + shared daemon)"
  homepage "https://github.com/noorulislam770/hyprpilot"
  version "0.28.1"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/noorulislam770/hyprpilot/releases/download/v0.28.1/hyprpilot-v0.28.1-macos-aarch64.tar.gz"
      sha256 "995fa81a8f4ad851ea5e7723a7593192b7c068687758f63311ba9e72458a862c"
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
    assert_match "0.28.1", shell_output("#{bin}/hyprpilot-tui --version")
  end
end

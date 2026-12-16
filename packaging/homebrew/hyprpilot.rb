class Hyprpilot < Formula
  desc "Lightweight AI assistant (GTK4 GUI + Ratatui TUI + shared daemon)"
  homepage "https://github.com/noorulislam770/hyprpilot"
  version "0.30.0"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/noorulislam770/hyprpilot/releases/download/v0.30.0/hyprpilot-v0.30.0-macos-aarch64.tar.gz"
      sha256 "f57e13483d6f9b49527ee052cf8571f65f86547e6dd2d9a55d61211885090c5b"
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
    assert_match "0.30.0", shell_output("#{bin}/hyprpilot-tui --version")
  end
end

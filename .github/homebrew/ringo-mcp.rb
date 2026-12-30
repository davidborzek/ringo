# Template — placeholders (__VERSION__, __BASE__, __SHA_*__) are filled in by the
# `homebrew` job in release-plz.yml and the result is pushed to the tap repo.
class RingoMcp < Formula
  desc "MCP server over stdio exposing ringo SIP agents for LLM-driven telephony"
  homepage "https://github.com/davidborzek/ringo"
  version "__VERSION__"
  license "MIT"

  depends_on "spandsp"
  depends_on "opus"

  # Apple Silicon only: no Intel macOS binaries are built, so `depends_on`
  # refuses the install there. The `on_intel` stub only gives brew a URL to load
  # the formula with (`brew readall` fails without one); it's never fetched.
  on_macos do
    depends_on arch: :arm64

    on_arm do
      url "__BASE__/ringo-mcp-__VERSION__-aarch64-apple-darwin.tar.gz"
      sha256 "__SHA_DARWIN_ARM__"
    end
    on_intel do
      url "__BASE__/ringo-mcp-__VERSION__-aarch64-apple-darwin.tar.gz"
      sha256 "__SHA_DARWIN_ARM__"
    end
  end

  on_linux do
    on_arm do
      url "__BASE__/ringo-mcp-__VERSION__-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "__SHA_LINUX_ARM__"
    end
    on_intel do
      url "__BASE__/ringo-mcp-__VERSION__-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "__SHA_LINUX_X64__"
    end
  end

  def install
    bin.install "ringo-mcp"
  end

  test do
    system bin/"ringo-mcp", "--version"
  end
end

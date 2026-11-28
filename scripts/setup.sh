#!/bin/sh
# Install what Claude Deck needs to build and run on macOS:
#   - Xcode Command Line Tools (compiler and linker)
#   - Rust, through rustup
#   - the Claude Code CLI (`claude`), through Anthropic's native installer
# Anything already installed is left alone, so this is safe to run again.
set -e
cd "$(dirname "$0")/.."

# Xcode Command Line Tools. The installer is a system dialog, so stop here and
# ask for a rerun once it finishes.
if ! xcode-select -p >/dev/null 2>&1; then
  echo "Installing Xcode Command Line Tools. Finish the dialog, then run this script again."
  xcode-select --install
  exit 1
fi

# Rust
if [ -x "$HOME/.cargo/bin/cargo" ] || command -v cargo >/dev/null 2>&1; then
  echo "Rust is already installed."
else
  echo "Installing Rust..."
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
fi
[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"

# Claude Code CLI
if command -v claude >/dev/null 2>&1 || [ -x "$HOME/.local/bin/claude" ]; then
  echo "Claude Code is already installed."
else
  echo "Installing Claude Code..."
  curl -fsSL https://claude.ai/install.sh | bash
fi

echo
echo "Done. Next:"
echo "  1. Open a new terminal so Rust and claude are on your PATH."
echo "  2. Run 'claude' once and sign in."
echo "  3. Run 'cargo run --release' (or ./scripts/bundle.sh for the .app)."

#!/bin/sh
# Build Claude Deck from this checkout and install it, starting from a bare
# Mac: installs the Xcode Command Line Tools, Rust and Claude Code if they're
# missing (scripts/setup.sh), then builds the app into /Applications.
set -e
cd "$(dirname "$0")/.."
./scripts/setup.sh
./scripts/bundle.sh --install
echo
echo "Open Claude Deck from Applications (or the Desktop shortcut)."

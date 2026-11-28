#!/bin/sh
# Download the latest pre-built Claude Deck from GitHub Releases and install it:
#   curl -fsSL https://raw.githubusercontent.com/jderifaj/claude-deck/main/scripts/install-release.sh | sh
# The installer puts Claude Deck.app in /Applications and installs the Claude
# Code CLI if it's missing. Nothing needs building.
set -e
REPO=jderifaj/claude-deck
URL=$(curl -fsSL "https://api.github.com/repos/$REPO/releases/latest" \
  | sed -n 's/.*"browser_download_url": *"\([^"]*\.pkg\)".*/\1/p' | head -1)
if [ -z "$URL" ]; then
  echo "No Claude Deck release found at https://github.com/$REPO/releases" >&2
  exit 1
fi
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
echo "Downloading $URL"
curl -fL --progress-bar -o "$WORK/Claude-Deck.pkg" "$URL"
echo "Installing (macOS asks for your password)..."
sudo installer -pkg "$WORK/Claude-Deck.pkg" -target /
echo "Installed. Open Claude Deck from Applications."

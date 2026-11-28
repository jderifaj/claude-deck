#!/bin/sh
# Build the downloadable installers in ./dist:
#   dist/Claude-Deck-<version>.pkg   installs Claude Deck.app into /Applications,
#                                    and the Claude Code CLI if it's missing
#   dist/Claude-Deck-<version>.zip   the app alone, to drag into Applications
# Pass --universal (as the release workflow does) for Apple silicon + Intel.
set -e
cd "$(dirname "$0")/.."
./scripts/bundle.sh "$@"

VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
APP="dist/Claude Deck.app"
PKG="dist/Claude-Deck-$VERSION.pkg"
ZIP="dist/Claude-Deck-$VERSION.zip"
# Only offer the install on the Mac types the binary was built for.
ARCHS=$(lipo -archs "$APP/Contents/MacOS/claude-deck" | tr ' ' ',')
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

# Stage the app as it will sit on disk.
mkdir -p "$WORK/root/Applications"
ditto --noextattr --noqtn --noacl "$APP" "$WORK/root/Applications/Claude Deck.app"

# Not relocatable: otherwise Installer "updates" any other copy with the same
# bundle id it finds (such as dist/Claude Deck.app) instead of /Applications.
pkgbuild --analyze --root "$WORK/root" "$WORK/components.plist" >/dev/null
plutil -replace 0.BundleIsRelocatable -bool NO "$WORK/components.plist"

# pkgbuild may print "write: Permission denied" a few times: it can't copy
# macOS's protected com.apple.provenance attribute. The package is fine.
pkgbuild \
  --root "$WORK/root" \
  --component-plist "$WORK/components.plist" \
  --install-location / \
  --scripts scripts/pkg \
  --identifier local.claude-deck \
  --version "$VERSION" \
  "$WORK/component.pkg"

cat > "$WORK/distribution.xml" <<XML
<?xml version="1.0" encoding="utf-8"?>
<installer-gui-script minSpecVersion="2">
  <title>Claude Deck $VERSION</title>
  <welcome mime-type="text/plain"><![CDATA[This installs Claude Deck in your Applications folder.

Claude Deck runs Claude Code in each window. If the Claude Code CLI isn't installed yet, the installer downloads it from claude.ai for you. Sign in to it the first time a window opens.]]></welcome>
  <options customize="never" require-scripts="false" hostArchitectures="$ARCHS"/>
  <domains enable_localSystem="true"/>
  <choices-outline><line choice="default"/></choices-outline>
  <choice id="default" title="Claude Deck"><pkg-ref id="local.claude-deck"/></choice>
  <pkg-ref id="local.claude-deck" version="$VERSION">component.pkg</pkg-ref>
</installer-gui-script>
XML

rm -f "$PKG" "$ZIP"
productbuild --distribution "$WORK/distribution.xml" --package-path "$WORK" "$PKG"
ditto -c -k --keepParent "$APP" "$ZIP"
echo "Built $PKG"
echo "Built $ZIP"

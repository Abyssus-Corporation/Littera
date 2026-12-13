#!/bin/sh
# Builds target/Littera.app. Notifications and running at login need the bundle.
set -eu
cd "$(dirname "$0")/.."

# LITTERA_BINARY packages an executable built elsewhere (the universal one in releases).
binary=${LITTERA_BINARY:-}
if [ -z "$binary" ]; then
  cargo build --release
  binary=target/release/littera
fi
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
app=target/Littera.app

rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp assets/icons/Littera.icns "$app/Contents/Resources/"
cp "$binary" "$app/Contents/MacOS/Littera"
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleIdentifier</key><string>com.abyssus.littera</string>
  <key>CFBundleName</key><string>Littera</string>
  <key>CFBundleExecutable</key><string>Littera</string>
  <key>CFBundleIconFile</key><string>Littera</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST
# Ad hoc signature: enough to run locally, not to distribute.
codesign --force --sign - "$app"
# Makes macOS reread the bundle, icon included, after copying it over an older one.
touch "$app"
echo "Built $app"

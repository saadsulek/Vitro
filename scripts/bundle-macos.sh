#!/usr/bin/env bash
set -euo pipefail

export PATH="$HOME/.cargo/bin:/opt/homebrew/bin:$PATH"

ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
APP_DIR="$ROOT_DIR/target/release/Vitro.app"
CONTENTS_DIR="$APP_DIR/Contents"
MACOS_DIR="$CONTENTS_DIR/MacOS"
RESOURCES_DIR="$CONTENTS_DIR/Resources"

echo "[Vitro] Building optimized release binary..."
cargo build --release --manifest-path "$ROOT_DIR/Cargo.toml" --bin vitro

echo "[Vitro] Assembling Vitro.app bundle at $APP_DIR..."
rm -rf "$APP_DIR"
mkdir -p "$MACOS_DIR" "$RESOURCES_DIR"

cp "$ROOT_DIR/target/release/vitro" "$MACOS_DIR/Vitro"
chmod +x "$MACOS_DIR/Vitro"

if [[ -f "$ROOT_DIR/assets/AppIcon.icns" ]]; then
    cp "$ROOT_DIR/assets/AppIcon.icns" "$RESOURCES_DIR/AppIcon.icns"
fi

cat > "$CONTENTS_DIR/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key>
    <string>en</string>
    <key>CFBundleDisplayName</key>
    <string>Vitro</string>
    <key>CFBundleExecutable</key>
    <string>Vitro</string>
    <key>CFBundleIconFile</key>
    <string>AppIcon</string>
    <key>CFBundleIconName</key>
    <string>AppIcon</string>
    <key>CFBundleIdentifier</key>
    <string>app.vitro.finder</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>CFBundleName</key>
    <string>Vitro</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>0.1.0</string>
    <key>CFBundleVersion</key>
    <string>1</string>
    <key>LSMinimumSystemVersion</key>
    <string>14.0</string>
    <key>NSHighResolutionCapable</key>
    <true/>
    <key>NSPrincipalClass</key>
    <string>NSApplication</string>
    <key>NSRequiresAquaSystemAppearance</key>
    <false/>
    <key>NSSupportsAutomaticGraphicsSwitching</key>
    <true/>
</dict>
</plist>
PLIST

echo "[Vitro] Ad-hoc signing Vitro.app..."
codesign --force --deep --sign - "$APP_DIR"
touch "$APP_DIR"

if [[ "${1:-}" != "--keep-cache" ]]; then
    echo "[Vitro] Pruning intermediate Cargo build caches to keep workspace compact..."
    rm -rf \
        "$ROOT_DIR/target/debug" \
        "$ROOT_DIR/target/tmp" \
        "$ROOT_DIR/target/.rustc_info.json" \
        "$ROOT_DIR/target/CACHEDIR.TAG" \
        "$ROOT_DIR/target/release/build" \
        "$ROOT_DIR/target/release/deps" \
        "$ROOT_DIR/target/release/examples" \
        "$ROOT_DIR/target/release/incremental" \
        "$ROOT_DIR/target/release/.fingerprint" \
        "$ROOT_DIR/target/release/.cargo-lock" \
        "$ROOT_DIR/target/release/.cargo-build-lock" \
        "$ROOT_DIR/target/release/.cargo-artifact-lock" \
        "$ROOT_DIR/target/release/vitro" \
        "$ROOT_DIR/target/release/vitro.d"
fi

echo "[Vitro] Built bundle: $APP_DIR"
du -sh "$APP_DIR" "$ROOT_DIR"

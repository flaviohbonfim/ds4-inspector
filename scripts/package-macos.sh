#!/usr/bin/env bash
set -euo pipefail

APP_NAME="DS4 Inspector"
BIN_NAME="ds4-inspector"
BUNDLE_ID="io.github.flaviohbonfim.ds4-inspector"

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VERSION="${1:-}"
if [[ -z "$VERSION" ]]; then
  VERSION="$(awk -F '"' '/^version = "/ { print $2; exit }' "$ROOT_DIR/Cargo.toml")"
fi
VERSION="${VERSION#v}"

DIST_DIR="$ROOT_DIR/dist"
APP_DIR="$DIST_DIR/${APP_NAME}.app"
CONTENTS_DIR="$APP_DIR/Contents"
MACOS_DIR="$CONTENTS_DIR/MacOS"
RESOURCES_DIR="$CONTENTS_DIR/Resources"
DMG_STAGING="$DIST_DIR/dmg-root"

ARCH="$(uname -m)"
if [[ "$ARCH" == "arm64" ]]; then
  ARCH_LABEL="arm64"
else
  ARCH_LABEL="$ARCH"
fi

echo "==> Building ${APP_NAME} v${VERSION} (${ARCH_LABEL})..."
cargo build --release --manifest-path "$ROOT_DIR/Cargo.toml"

rm -rf "$APP_DIR" "$DMG_STAGING"
mkdir -p "$MACOS_DIR" "$RESOURCES_DIR" "$DMG_STAGING"

cp "$ROOT_DIR/target/release/${BIN_NAME}" "$MACOS_DIR/${BIN_NAME}"
chmod +x "$MACOS_DIR/${BIN_NAME}"
cp "$ROOT_DIR/assets/DS4Inspector.icns" "$RESOURCES_DIR/DS4Inspector.icns"

cat > "$CONTENTS_DIR/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key>
  <string>${APP_NAME}</string>
  <key>CFBundleDisplayName</key>
  <string>${APP_NAME}</string>
  <key>CFBundleIdentifier</key>
  <string>${BUNDLE_ID}</string>
  <key>CFBundleVersion</key>
  <string>${VERSION}</string>
  <key>CFBundleShortVersionString</key>
  <string>${VERSION}</string>
  <key>CFBundleExecutable</key>
  <string>${BIN_NAME}</string>
  <key>CFBundleIconFile</key>
  <string>DS4Inspector</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>LSMinimumSystemVersion</key>
  <string>13.0</string>
  <key>NSHighResolutionCapable</key>
  <true/>
</dict>
</plist>
EOF

echo "==> Ad-hoc signing ${APP_NAME}.app..."
codesign --force --deep --sign - "$APP_DIR"

ZIP_NAME="DS4-Inspector-${VERSION}-macos-${ARCH_LABEL}.zip"
DMG_NAME="DS4-Inspector-${VERSION}-macos-${ARCH_LABEL}.dmg"

rm -f "$DIST_DIR/$ZIP_NAME" "$DIST_DIR/$DMG_NAME" "$DIST_DIR/$ZIP_NAME.sha256" "$DIST_DIR/$DMG_NAME.sha256"

echo "==> Creating ${ZIP_NAME}..."
ditto -c -k --sequesterRsrc --keepParent "$APP_DIR" "$DIST_DIR/$ZIP_NAME"

echo "==> Creating ${DMG_NAME}..."
cp -R "$APP_DIR" "$DMG_STAGING/${APP_NAME}.app"
ln -s /Applications "$DMG_STAGING/Applications"
hdiutil create \
  -volname "${APP_NAME} ${VERSION}" \
  -srcfolder "$DMG_STAGING" \
  -ov \
  -format UDZO \
  "$DIST_DIR/$DMG_NAME" >/dev/null
rm -rf "$DMG_STAGING"

echo "==> Generating SHA-256 checksums..."
(cd "$DIST_DIR" && shasum -a 256 "$DMG_NAME" > "$DMG_NAME.sha256")
(cd "$DIST_DIR" && shasum -a 256 "$ZIP_NAME" > "$ZIP_NAME.sha256")

echo "==> Done! Artifacts in ${DIST_DIR}:"
ls -lh "$DIST_DIR/$DMG_NAME" "$DIST_DIR/$ZIP_NAME" "$DIST_DIR/$DMG_NAME.sha256" "$DIST_DIR/$ZIP_NAME.sha256"

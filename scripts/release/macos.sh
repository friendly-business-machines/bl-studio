#!/usr/bin/env bash
set -euo pipefail
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
arch=$(uname -m)
if [[ $arch == arm64 ]]; then arch=aarch64; fi
dmg="$PWD/target/downloads/bl-studio-$VERSION-macos-$arch.dmg"
app="$stage/image/BL Studio.app"
resources="$app/Contents/Resources"
mkdir -p target/downloads "$app/Contents/MacOS" "$resources"
install -m755 target/release/bl-studio "$app/Contents/MacOS/bl-studio"
cp LICENSE src/studio/{LICENSE-LUCIDE,fonts/OFL.txt} "$resources"
sed "s/VERSION/$VERSION/g" deploy/THIRD-PARTY-NOTICES > "$resources/THIRD-PARTY-NOTICES"
cat > "$app/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>io.github.friendly-business-machines.BlStudio</string>
<key>CFBundleName</key><string>BL Studio</string>
<key>CFBundleExecutable</key><string>bl-studio</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>${VERSION%%-*}</string>
<key>CFBundleVersion</key><string>$GITHUB_RUN_NUMBER</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
EOF
plutil -lint "$app/Contents/Info.plist"
if [[ -n ${APPLE_CERTIFICATE_BASE64:-} ]]; then
    keychain="$stage/sign.keychain-db"
    password=$(openssl rand -hex 32)
    security create-keychain -p "$password" "$keychain"
    security unlock-keychain -p "$password" "$keychain"
    echo "$APPLE_CERTIFICATE_BASE64" | base64 -D > "$stage/cert.p12"
    security import "$stage/cert.p12" -k "$keychain" -P "$APPLE_CERTIFICATE_PASSWORD" -T /usr/bin/codesign
    security set-key-partition-list -S apple-tool:,apple: -s -k "$password" "$keychain" >/dev/null
    security list-keychains -d user -s "$keychain"
    codesign --force --options runtime --timestamp --sign "${APPLE_SIGNING_IDENTITY:?}" "$app"
else
    codesign --force --sign - "$app"
fi
ln -s /Applications "$stage/image/Applications"
hdiutil create -volname 'BL Studio' -srcfolder "$stage/image" -format UDZO "$dmg"
if [[ -n ${APPLE_CERTIFICATE_BASE64:-} ]]; then
    codesign --timestamp --sign "$APPLE_SIGNING_IDENTITY" "$dmg"
    xcrun notarytool submit "$dmg" --apple-id "${APPLE_ID:?}" --password "${APPLE_APP_PASSWORD:?}" --team-id "${APPLE_TEAM_ID:?}" --wait
    xcrun stapler staple "$dmg"
fi
hdiutil attach -nobrowse -mountpoint "$stage/mount" "$dmg"
app="$stage/mount/BL Studio.app"
codesign --verify --strict "$app"
test "$("$app/Contents/MacOS/bl-studio" --version)" = "bl-studio $VERSION"
hdiutil detach "$stage/mount"

#!/usr/bin/env bash
set -euo pipefail
id=io.github.friendly_business_machines.BlStudio
sdk=org.freedesktop.Sdk
version=$(scripts/release/version.py)
binary=${1:-target/release/bl-studio}
output=${2:-target/downloads}
branch=stable
if [[ "$version" == *-* ]]; then branch=beta; fi
mkdir -p target "$output"
stage=$(mktemp -d "$PWD/target/flatpak.XXXXXXXX")
trap 'rm -rf "$stage"' EXIT
app=$stage/app
# The SDK runtime supplies Git and build tools inside the sandbox.
flatpak build-init "$app" "$id" "$sdk" "$sdk" 25.08
install -Dm755 "$binary" "$app/files/libexec/bl-studio"
mkdir -p "$app/files/bin"
install -m755 deploy/{bl-studio,bl-studio-install-codex,codex} "$app/files/bin/"
install -Dm644 "deploy/$id.desktop" "$app/files/share/applications/$id.desktop"
# Use the SDK renderer so export works without a host SVG loader.
icon="$app/files/share/icons/hicolor/128x128/apps/$id.png"
mkdir -p "$(dirname "$icon")"
flatpak build "$app" rsvg-convert -w 128 -h 128 < public/mark.svg > "$icon"
docs=$app/files/share/doc/bl-studio
mkdir -p "$docs"
cp LICENSE src/studio/{LICENSE-LUCIDE,fonts/OFL.txt} "$docs"
sed "s/VERSION/$version/g" deploy/THIRD-PARTY-NOTICES > "$docs/THIRD-PARTY-NOTICES"
flatpak build-finish --command=bl-studio --socket=wayland --socket=fallback-x11 \
    --share=ipc --share=network --device=dri --filesystem=xdg-documents --filesystem=xdg-download \
    '--filesystem=~/Projects' --filesystem=~/.gitconfig:ro "$app"
test "$(flatpak build --runtime "$app" /app/bin/bl-studio --version)" = "bl-studio $version"
flatpak build --runtime "$app" git --version
if [[ ${CHECK_OPTIONAL_TOOLS:-0} == 1 ]]; then
    # Use an empty profile. No account, login or model request is needed.
    flatpak build --runtime --share=network "$app" sh -ec '
        export HOME=/var/home/test XDG_DATA_HOME=/var/home/test/data
        mkdir -p "$HOME"
        . /usr/lib/sdk/rust-stable/enable.sh
        cargo --version
        rustc --version
        bl-studio-install-codex
        codex --version
        codex login status 2>&1 | grep -i "not logged in"
    '
fi
flatpak build-export "$stage/repo" "$app" "$branch"
flatpak build-bundle --runtime-repo=https://dl.flathub.org/repo/flathub.flatpakrepo \
    "$stage/repo" "$output/bl-studio-$version-linux-$(uname -m).flatpak" "$id" "$branch"

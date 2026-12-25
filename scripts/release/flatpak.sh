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
# The SDK runtime supplies Git and Zenity inside the sandbox.
flatpak build-init "$app" "$id" "$sdk" "$sdk" 25.08
install -Dm755 "$binary" "$app/files/bin/bl-studio"
install -Dm644 "deploy/$id.desktop" "$app/files/share/applications/$id.desktop"
install -Dm644 public/mark.svg "$app/files/share/icons/hicolor/scalable/apps/$id.svg"
docs=$app/files/share/doc/bl-studio
mkdir -p "$docs"
cp LICENSE src/studio/{LICENSE-LUCIDE,fonts/OFL.txt} "$docs"
sed "s/VERSION/$version/g" deploy/THIRD-PARTY-NOTICES > "$docs/THIRD-PARTY-NOTICES"
flatpak build-finish --command=bl-studio --socket=wayland --socket=fallback-x11 \
    --share=ipc --device=dri --filesystem=xdg-documents --filesystem=xdg-download \
    '--filesystem=~/Projects' --filesystem=~/.gitconfig:ro "$app"
test "$(flatpak build --runtime "$app" /app/bin/bl-studio --version)" = "bl-studio $version"
flatpak build --runtime "$app" git --version
flatpak build-export "$stage/repo" "$app" "$branch"
flatpak build-bundle --runtime-repo=https://dl.flathub.org/repo/flathub.flatpakrepo \
    "$stage/repo" "$output/bl-studio-$version-linux-$(uname -m).flatpak" "$id" "$branch"

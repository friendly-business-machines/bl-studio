#!/usr/bin/env bash
set -euo pipefail
version=$(scripts/release/version.py)
name=bl-studio-server-$version-linux-$(uname -m)
output=${1:-target/downloads}
binary=${CARGO_TARGET_DIR:-server/target}/release/bl-studio-server
test "$("$binary" --version)" = "bl-studio-server $version"
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
mkdir -p "$stage/$name" "$output"
cp "$binary" LICENSE src/studio/{LICENSE-LUCIDE,fonts/OFL.txt} \
    deploy/{README.md,example.env,bl-studio.service,Caddyfile.example,compose.yaml} "$stage/$name/"
sed "s/VERSION/$version/g" deploy/THIRD-PARTY-NOTICES > "$stage/$name/THIRD-PARTY-NOTICES"
tar -C "$stage" -czf "$output/$name.tar.gz" "$name"

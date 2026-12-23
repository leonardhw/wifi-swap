#!/bin/sh
# Builds dist/wifi-swap-<version>-macos.dmg for Apple silicon and Intel.
set -eu
cd "$(dirname "$0")/../.."
export MACOSX_DEPLOYMENT_TARGET=11.0
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
stage=target/macos-dmg
app="$stage/Wi-Fi Swap.app"
dmg="dist/wifi-swap-$version-macos.dmg"

for target in aarch64-apple-darwin x86_64-apple-darwin; do
    cargo build --release --locked --target "$target"
done

rm -rf "$stage"
mkdir -p "$app/Contents/MacOS" dist
lipo -create -output "$app/Contents/MacOS/wifi-swap" \
    target/aarch64-apple-darwin/release/wifi-swap \
    target/x86_64-apple-darwin/release/wifi-swap
mkdir -p "$app/Contents/Resources"
cp assets/app.icns "$app/Contents/Resources/"
sed "s/VERSION/$version/" packaging/macos/Info.plist > "$app/Contents/Info.plist"
plutil -lint "$app/Contents/Info.plist"
# Ad-hoc signature: enough to run, but not trusted by Gatekeeper.
codesign --force --sign - "$app"
codesign --verify --strict "$app"
ln -s /Applications "$stage/Applications"
hdiutil create -volname "Wi-Fi Swap" -srcfolder "$stage" -format UDZO -ov "$dmg"

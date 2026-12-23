#!/bin/sh
# Regenerates the committed icons from the SVGs. Builds do not need this.
# Requires macOS (for iconutil) and Node.js; npx fetches the SVG renderer.
set -eu
cd "$(dirname "$0")"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

# render <name> <pixels> <output>
render() {
    npx --yes @resvg/resvg-js-cli@2.6.2-beta.1 --fit-width "$2" "$1.svg" "$3" >/dev/null
}

for state in a b switching other disconnected; do
    for px in 32 64; do
        render "tray-$state" "$px" "tray-$state-$px.png"
    done
done

iconset="$tmp/app.iconset"
mkdir "$iconset"
# The smallest sizes use app-small.svg; the full design smudges there.
render app-small 16 "$iconset/icon_16x16.png"
render app 32 "$iconset/icon_16x16@2x.png"
for px in 32 128 256 512; do
    render app "$px" "$iconset/icon_${px}x$px.png"
    render app $((px * 2)) "$iconset/icon_${px}x$px@2x.png"
done
iconutil -c icns -o app.icns "$iconset"

# An .ico is a small directory followed by the PNGs themselves.
for px in 16 24; do
    render app-small "$px" "$tmp/$px.png"
done
for px in 32 48 64 256; do
    render app "$px" "$tmp/$px.png"
done
node - "$tmp" <<'JS'
const fs = require("node:fs");
const sizes = [16, 24, 32, 48, 64, 256];
const images = sizes.map((px) => fs.readFileSync(`${process.argv[2]}/${px}.png`));
const header = Buffer.alloc(6 + 16 * sizes.length);
header.writeUInt16LE(1, 2);
header.writeUInt16LE(sizes.length, 4);
let offset = header.length;
sizes.forEach((px, i) => {
    const entry = 6 + 16 * i;
    header.writeUInt8(px % 256, entry);
    header.writeUInt8(px % 256, entry + 1);
    header.writeUInt16LE(1, entry + 4);
    header.writeUInt16LE(32, entry + 6);
    header.writeUInt32LE(images[i].length, entry + 8);
    header.writeUInt32LE(offset, entry + 12);
    offset += images[i].length;
});
fs.writeFileSync("app.ico", Buffer.concat([header, ...images]));
JS

#!/bin/sh
# Draw the app's icons (app/src-tauri/icons, not tray/) from the two drawings in
# icons/source: icon.svg, and icon-small.svg for 32 px and below, where the full one's
# details blur. Run by hand on macOS after a drawing changes, and commit what it writes.
# Needs rsvg-convert (librsvg), magick (ImageMagick) and iconutil (macOS).
set -eu
cd "$(dirname "$0")/../app/src-tauri/icons"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# draw SIZE FILE: the drawing for that size
draw() {
    if [ "$1" -le 32 ]; then from=source/icon-small.svg; else from=source/icon.svg; fi
    rsvg-convert -w "$1" -h "$1" "$from" -o "$2"
}

draw 32 32x32.png
draw 128 128x128.png
draw 256 128x128@2x.png
draw 512 icon.png
draw 50 StoreLogo.png
for size in 30 44 71 89 107 142 150 284 310; do
    draw "$size" "Square${size}x${size}Logo.png"
done

# Windows
for size in 16 24 32 48 64 256; do draw "$size" "$work/$size.png"; done
magick "$work/16.png" "$work/24.png" "$work/32.png" "$work/48.png" "$work/64.png" \
    "$work/256.png" icon.ico

# macOS: Apple's grid leaves a margin, the tile is 824 of 1024. The drawing's tile is 480
# of 512, so it is drawn at 824/960 of the size and centred.
mkdir "$work/icon.iconset"
mac() {
    if [ "$1" -le 32 ]; then from=source/icon-small.svg; else from=source/icon.svg; fi
    inner=$(awk "BEGIN { print $1 * 824 / 960 }")
    offset=$(awk "BEGIN { print ($1 - $1 * 824 / 960) / 2 }")
    rsvg-convert -w "$inner" -h "$inner" --page-width "$1" --page-height "$1" \
        --left "$offset" --top "$offset" "$from" -o "$work/icon.iconset/$2"
}
for size in 16 32 128 256 512; do
    mac "$size" "icon_${size}x${size}.png"
    mac "$((size * 2))" "icon_${size}x${size}@2x.png"
done
iconutil -c icns "$work/icon.iconset" -o icon.icns

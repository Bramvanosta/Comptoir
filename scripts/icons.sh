#!/bin/sh
# Writes the icons of the desktop application, src-tauri/icons/, from their sources in
# src-tauri/icons/source/: every platform icon from icon.svg by `tauri icon`, then the small sizes
# from the tiles drawn on their own grid, never reduced: 32x32.png from tile-32.svg and, in
# icon.icns, the 16 px image from tile-16.svg and the 32 px ones (16 px at 2x, 32 px) from
# tile-32.svg. On macOS, whose iconutil unpacks and packs icon.icns. The written icons are
# committed.
for tool in tauri iconutil; do
  if ! command -v "$tool" > /dev/null; then
    echo "scripts/icons.sh: $tool is missing (iconutil comes with macOS; run the script with pnpm icons), no icon was written." >&2
    exit 1
  fi
done
icons=src-tauri/icons
source=$icons/source
work=$(mktemp -d) || exit 1
trap 'rm -rf "$work"' EXIT
tauri icon "$source/icon.svg" --output "$icons" &&
  tauri icon "$source/tile-16.svg" --output "$work/16" --png 16 &&
  tauri icon "$source/tile-32.svg" --output "$work/32" --png 32 &&
  iconutil --convert iconset "$icons/icon.icns" --output "$work/icon.iconset" || exit 1
cp "$work/16/16x16.png" "$work/icon.iconset/icon_16x16.png" &&
  cp "$work/32/32x32.png" "$work/icon.iconset/icon_16x16@2x.png" &&
  cp "$work/32/32x32.png" "$work/icon.iconset/icon_32x32.png" &&
  cp "$work/32/32x32.png" "$icons/32x32.png" &&
  iconutil --convert icns "$work/icon.iconset" --output "$icons/icon.icns"

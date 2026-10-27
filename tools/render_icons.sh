#!/bin/sh
# Renders the app's PNG and ICO icons from crates/gui/assets/icons/its4tasks.svg.
# Run it by hand after changing the SVG, and commit the results: builds never
# run it. Needs rsvg-convert (librsvg) and magick (ImageMagick).
set -eu
cd "$(dirname "$0")/../crates/gui/assets/icons"
for size in 16 32 48 64 128 256 512; do
  rsvg-convert -w "$size" -h "$size" its4tasks.svg -o "$size.png"
done
magick 16.png 32.png 48.png 256.png its4tasks.ico

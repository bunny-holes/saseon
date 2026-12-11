#!/usr/bin/env bash
# Takes the Linux pictures of the gallery on a machine without a screen: X11 in Xvfb, drawn by wgpu on Vulkan (lavapipe
# when there is no GPU), at scale 2 as the other pictures. Needs xvfb, x11-apps and imagemagick; writes target/shots.
set -euo pipefail
cd "$(dirname "$0")/.."

cargo build --locked -p saseon-gallery
out=target/shots
mkdir -p "$out"
for look in light dark; do
  env -u WAYLAND_DISPLAY xvfb-run -a -s "-screen 0 2400x2000x24" bash -c '
    GPUI_X11_SCALE_FACTOR=2 SASEON_APPEARANCE="$1" target/debug/saseon-gallery &
    app=$!
    sleep 10
    xwd -name saseon -silent | convert xwd:- "png:$2"
    kill "$app"
  ' _ "$look" "$out/linux-$look.png"
done

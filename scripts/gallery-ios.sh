#!/usr/bin/env bash
# Builds the gallery for the iOS simulator into target/ios/saseon.app. With `install`, puts it on the booted simulator;
# with `shots`, also takes a picture in each look into target/shots, and gives the simulator its look back.
set -euo pipefail
cd "$(dirname "$0")/.."

target=aarch64-apple-ios-sim
IPHONEOS_DEPLOYMENT_TARGET=15.0 cargo build --locked -p saseon-gallery --bin saseon-gallery --target "$target"
app=target/ios/saseon.app
rm -rf "$app"
mkdir -p "$app"
cp "target/$target/debug/saseon-gallery" "$app/"
cp gallery/ios/Info.plist "$app/"
codesign --force --sign - "$app"

case "${1-}" in
  install | shots) xcrun simctl install booted "$app" ;;
esac
if [ "${1-}" = shots ]; then
  id=dev.xiyo.saseon.gallery
  was=$(xcrun simctl ui booted appearance)
  xcrun simctl status_bar booted override --time 9:41 --dataNetwork wifi --wifiBars 3 --cellularMode active \
    --cellularBars 4 --batteryState charged --batteryLevel 100
  # Launched once first, so the pictures have no "back to the app before" link in the status bar.
  xcrun simctl launch booted "$id" > /dev/null
  sleep 3
  mkdir -p target/shots
  for look in light dark; do
    xcrun simctl terminate booted "$id"
    xcrun simctl ui booted appearance "$look"
    xcrun simctl launch booted "$id" > /dev/null
    sleep 4
    xcrun simctl io booted screenshot --type=png "target/shots/ios-$look.png" 2> /dev/null
  done
  xcrun simctl terminate booted "$id"
  xcrun simctl ui booted appearance "$was"
  xcrun simctl status_bar booted clear
fi

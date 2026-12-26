#!/bin/sh
# Makes the Dock plugin. Tauri runs this before it puts the Mac app together.
set -e
cd "$(dirname "$0")"
OUT=../target/PushAs.docktileplugin
rm -rf "$OUT"
mkdir -p "$OUT/Contents/MacOS"
cp Info.plist "$OUT/Contents/"
clang -Os -Wall -Werror -fobjc-arc -framework Cocoa -bundle -arch arm64 -arch x86_64 -mmacosx-version-min=10.13 \
  tile.m -o "$OUT/Contents/MacOS/PushAs"
# shortcut: signed without a certificate, notarizing with one from Apple would need that one here too.
codesign --force --sign - "$OUT"

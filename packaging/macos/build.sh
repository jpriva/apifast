#!/usr/bin/env sh
# Builds the macOS packages of apifast into target/packages: apifast.app as a
# .dmg, and the command line as a .tar.gz, both universal (Apple Silicon and
# Intel).
#
#   packaging/macos/build.sh
#
# Needs the Xcode command line tools (lipo, sips, iconutil, hdiutil). The app
# is signed ad hoc only: without a developer signature and notarization,
# Gatekeeper asks before opening it the first time.
set -eu

cd "$(dirname "$0")/../.."
out=target/packages
mkdir -p "$out"

targets="aarch64-apple-darwin x86_64-apple-darwin"
rustup target add $targets
# Every crate of Cargo.lock, also those of other systems: the build script of
# apifast-gui reads them offline to list the licenses.
cargo fetch --locked
for target in $targets; do
    cargo build --release --locked -p apifast-cli -p apifast-gui --target "$target"
done
mkdir -p target/universal
for bin in apifast apifast-gui; do
    lipo -create -output "target/universal/$bin" \
        "target/aarch64-apple-darwin/release/$bin" "target/x86_64-apple-darwin/release/$bin"
done

version=$(cargo metadata --no-deps --format-version 1 --locked \
    | python3 -c "import json,sys; print(next(p['version'] for p in json.load(sys.stdin)['packages'] if p['name']=='apifast-gui'))")

work=target/macos
rm -rf "$work"
app=$work/apifast.app
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp target/universal/apifast-gui "$app/Contents/MacOS/"
cat > "$app/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleIdentifier</key><string>com.tryxtek.apifast</string>
  <key>CFBundleName</key><string>apifast</string>
  <key>CFBundleDisplayName</key><string>apifast</string>
  <key>CFBundleExecutable</key><string>apifast-gui</string>
  <key>CFBundleIconFile</key><string>apifast</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
EOF
plutil -lint "$app/Contents/Info.plist"

iconset=$work/apifast.iconset
mkdir -p "$iconset"
for size in 16 32 128 256 512; do
    sips -z $size $size packaging/macos/icon-1024.png --out "$iconset/icon_${size}x${size}.png" >/dev/null
    sips -z $((size * 2)) $((size * 2)) packaging/macos/icon-1024.png --out "$iconset/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$iconset" -o "$app/Contents/Resources/apifast.icns"

codesign --force --deep --sign - "$app"

# The .dmg shows the app next to a link to /Applications, to drag it there.
dmg=$work/dmg
mkdir -p "$dmg"
cp -R "$app" "$dmg/"
ln -s /Applications "$dmg/Applications"
hdiutil create -volname apifast -srcfolder "$dmg" -ov -format UDZO \
    "$out/apifast-$version-macos-universal.dmg"

cli=$work/apifast-$version-macos-universal
mkdir -p "$cli"
cp target/universal/apifast LICENSE-MIT LICENSE-APACHE "$cli/"
tar -czf "$out/apifast-$version-macos-universal.tar.gz" -C "$work" "$(basename "$cli")"

ls -l "$out"

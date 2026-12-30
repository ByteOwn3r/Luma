#!/bin/bash
set -euo pipefail
# Xcode does not load the user's shell profile. Include rustup and Homebrew locations.
export PATH="$HOME/.cargo/bin:/opt/homebrew/opt/rustup/bin:/usr/local/opt/rustup/bin:/opt/homebrew/bin:/usr/local/bin:$PATH"
if ! command -v cargo >/dev/null 2>&1; then
  echo "error: Cargo was not found. Install Rust with rustup or add its bin directory to ios/scripts/build-rust.sh." >&2
  exit 1
fi
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
export CARGO_TARGET_DIR="$ROOT/target/ios-rust"
mkdir -p "$BUILT_PRODUCTS_DIR" "$TARGET_TEMP_DIR"
LIBS=()
for ARCH in $ARCHS; do
  case "$PLATFORM_NAME:$ARCH" in
    iphoneos:arm64) TARGET=aarch64-apple-ios ;;
    iphonesimulator:arm64) TARGET=aarch64-apple-ios-sim ;;
    iphonesimulator:x86_64) TARGET=x86_64-apple-ios ;;
    *) echo "Unsupported platform/architecture: $PLATFORM_NAME:$ARCH" >&2; exit 1 ;;
  esac
  cargo build --manifest-path "$ROOT/Cargo.toml" --lib --no-default-features --features mobile-git,mobile-reader --release --locked --target "$TARGET"
  LIBS+=("$CARGO_TARGET_DIR/$TARGET/release/libnotes.a")
done
if [ "${#LIBS[@]}" -eq 1 ]; then
  cp "${LIBS[0]}" "$BUILT_PRODUCTS_DIR/libnotes.a"
else
  xcrun lipo -create "${LIBS[@]}" -output "$BUILT_PRODUCTS_DIR/libnotes.a"
fi

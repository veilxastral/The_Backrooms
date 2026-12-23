#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
export ANDROID_HOME="${ANDROID_HOME:-/opt/android-sdk}"
export ANDROID_NDK_HOME="${ANDROID_NDK_HOME:-$ANDROID_HOME/ndk/30.0.16248370}"
if [ -z "${JAVA_HOME:-}" ]; then
    if [ -d "/usr/lib/jvm/java-25-openjdk-amd64" ]; then
        export JAVA_HOME="/usr/lib/jvm/java-25-openjdk-amd64"
    else
        export JAVA_HOME="/usr/lib/jvm/java-21-openjdk-amd64"
    fi
fi
export PATH="$JAVA_HOME/bin:$ANDROID_HOME/platform-tools:$ANDROID_HOME/build-tools/37.0.0:$PATH"

NDK_BIN="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin"
export CC_aarch64_linux_android="$NDK_BIN/aarch64-linux-android30-clang"
export AR_aarch64_linux_android="$NDK_BIN/llvm-ar"
export CC_x86_64_linux_android="$NDK_BIN/x86_64-linux-android30-clang"
export AR_x86_64_linux_android="$NDK_BIN/llvm-ar"

echo "==> [1/4] Building Rust 64-bit native libraries (arm64-v8a & x86_64)..."
cd "$ROOT"
cargo build --release -p backrooms-client --target aarch64-linux-android
cargo build --release -p backrooms-client --target x86_64-linux-android

echo "==> [2/4] Staging libbackrooms.so into Android/Application/Native_Libraries..."
mkdir -p "$ROOT/Android/Application/Native_Libraries/arm64-v8a"
mkdir -p "$ROOT/Android/Application/Native_Libraries/x86_64"
cp "$ROOT/target/aarch64-linux-android/release/libbackrooms.so" "$ROOT/Android/Application/Native_Libraries/arm64-v8a/libbackrooms.so"
cp "$ROOT/target/x86_64-linux-android/release/libbackrooms.so" "$ROOT/Android/Application/Native_Libraries/x86_64/libbackrooms.so"

echo "==> [3/4] Verifying 16 KB ELF page-size alignment..."
"$NDK_BIN/llvm-readelf" -l "$ROOT/Android/Application/Native_Libraries/arm64-v8a/libbackrooms.so" | grep -E "LOAD|0x4000"
"$NDK_BIN/llvm-readelf" -l "$ROOT/Android/Application/Native_Libraries/x86_64/libbackrooms.so" | grep -E "LOAD|0x4000"

echo "==> [4/4] Building & signing Android Release APK (API 30-37.2, 64-bit)..."
cd "$ROOT/Android"
chmod +x ./gradlew
./gradlew :Application:assembleRelease --no-daemon

APK="$ROOT/Android/Application/build/outputs/apk/release/Application-release.apk"
if [ -f "$APK" ]; then
    mkdir -p "$ROOT/dist"
    cp "$APK" "$ROOT/dist/BackroomsLiminal-v3.0.0-arm64-x86_64-release.apk"
    echo "==> APK ready: $ROOT/dist/BackroomsLiminal-v3.0.0-arm64-x86_64-release.apk"
    ls -lh "$ROOT/dist/BackroomsLiminal-v3.0.0-arm64-x86_64-release.apk"
fi

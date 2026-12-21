#!/usr/bin/env bash
set -euo pipefail
: "${ANDROID_NDK_HOME:?Set ANDROID_NDK_HOME to the Android NDK root}"
bin="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin"
build_native(){
  local abi=$1 target=$2 clang=$3
  local var="CARGO_TARGET_${target^^}_LINKER"
  env CC="$bin/${clang}24-clang" AR="$bin/llvm-ar" "${var//-/_}=$bin/${clang}24-clang" \
    RUSTFLAGS='-C link-arg=-Wl,-z,max-page-size=16384' \
    cargo build --locked --release --target "$target"
  mkdir -p "dist/lib/$abi"
  cp "target/$target/release/libuma.so" "dist/lib/$abi/libuma.so"
}
build_native armeabi-v7a armv7-linux-androideabi armv7a-linux-androideabi
build_native arm64-v8a aarch64-linux-android aarch64-linux-android
build_native x86 i686-linux-android i686-linux-android
build_native x86_64 x86_64-linux-android x86_64-linux-android

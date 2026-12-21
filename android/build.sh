#!/usr/bin/env bash
set -euo pipefail
: "${ANDROID_HOME:?Point ANDROID_HOME to your Android SDK}"
tools="$ANDROID_HOME/build-tools/35.0.0"
platform="$ANDROID_HOME/platforms/android-35/android.jar"
stdlib="$(dirname "$(realpath "$(command -v kotlinc)")")/../lib/kotlin-stdlib.jar"
out=dist
version=$(node -p 'require("./package.json").version')
case "${1:-debug}" in
  release)
    : "${UMA_KEYSTORE:?Set UMA_KEYSTORE to a private keystore outside the repository}"
    : "${UMA_PASSWORD_FILE:?Set UMA_PASSWORD_FILE to a private password file}"
    keyfile="$UMA_KEYSTORE"
    password="file:$UMA_PASSWORD_FILE"
    alias_name=umastudio
    base="$out/UmaStudio-$version"
    ;;
  debug)
    keyfile="$out/debug.keystore"
    password=pass:android
    alias_name=androiddebugkey
    base="$out/UmaStudio-debug"
    ;;
  *) echo "Usage: bash android/build.sh [debug|release]" >&2; exit 2 ;;
esac
mkdir -p "$out"
if [[ "$alias_name" == androiddebugkey && ! -f "$keyfile" ]]; then
  keytool -genkeypair -keystore "$keyfile" -storepass android -alias "$alias_name" -keypass android -dname "CN=Android Debug,O=Android,C=US" -keyalg RSA -keysize 2048 -validity 10000
fi
work=$(mktemp -d "$out/build.XXXXXX")
mkdir "$work/assets"
cp node_modules/lucide/LICENSE "$work/assets/Lucide.txt"
cp android/ThirdParty.txt "$work/assets/"
cp -r android/res "$work/res"
node android/icons.mjs "$work/res/drawable"
kotlinc android/*.kt -jvm-target 1.8 -classpath "$platform" -d "$work/app.jar"
java -cp "$tools/lib/d8.jar" com.android.tools.r8.R8 --release --min-api 24 --lib "$platform" \
  --pg-conf android/keep.pro --output "$work" "$work/app.jar" "$stdlib"
"$tools/aapt" package -f -M android/AndroidManifest.xml -S "$work/res" -A "$work/assets" -I "$platform" -F "$work/base.apk"
cp -r "$out/lib" "$work/lib"
package_apk() {
  local suffix=$1 apk="$base-$1.apk"
  shift
  cp "$work/base.apk" "$work/$suffix.apk"
  (cd "$work" && "$tools/aapt" add "$suffix.apk" classes.dex "$@")
  "$tools/zipalign" -P 16 -f 4 "$work/$suffix.apk" "$work/aligned.apk"
  "$tools/apksigner" sign --ks "$keyfile" --ks-key-alias "$alias_name" --ks-pass "$password" --out "$apk" "$work/aligned.apk"
  "$tools/apksigner" verify --verbose "$apk"
  "$tools/aapt" dump badging "$apk" | grep -E 'package:|native-code:|sdkVersion:'
}
package_apk 32bit lib/armeabi-v7a/libuma.so lib/x86/libuma.so
package_apk 64bit lib/arm64-v8a/libuma.so lib/x86_64/libuma.so
package_apk universal lib/armeabi-v7a/libuma.so lib/arm64-v8a/libuma.so lib/x86/libuma.so lib/x86_64/libuma.so

#!/usr/bin/env bash
set -eu
: "${ANDROID_HOME:?Point ANDROID_HOME to your Android SDK}"
tools="$ANDROID_HOME/build-tools/35.0.0"
platform="$ANDROID_HOME/platforms/android-35/android.jar"
out=dist
work=$(mktemp -d "$out/build.XXXXXX")
mkdir "$work/classes" "$work/assets"
cp dist/assets/UmaStudio.html "$work/assets/"
javac --release 8 -classpath "$platform" -d "$work/classes" android/Studio.java
"$tools/d8" --lib "$platform" --min-api 24 --output "$work" "$work"/classes/com/fareezcen/umastudio/*.class
"$tools/aapt" package -f -M android/AndroidManifest.xml -S android/res -A "$work/assets" -I "$platform" -F "$work/raw.apk"
(cd "$work" && "$tools/aapt" add raw.apk classes.dex)
"$tools/zipalign" -f 4 "$work/raw.apk" "$work/aligned.apk"
case "${1:-debug}" in
  release)
    : "${UMA_KEYSTORE:?Set UMA_KEYSTORE to a private keystore outside the repository}"
    : "${UMA_PASSWORD_FILE:?Set UMA_PASSWORD_FILE to a private password file}"
    keyfile="$UMA_KEYSTORE"
    password="file:$UMA_PASSWORD_FILE"
    alias_name=umastudio
    apk="$out/UmaStudio-$(node -p 'require("./package.json").version').apk"
    ;;
  debug)
    keyfile="$out/debug.keystore"
    password=pass:android
    alias_name=androiddebugkey
    apk="$out/UmaStudio-debug.apk"
    if [ ! -f "$keyfile" ]; then
      keytool -genkeypair -keystore "$keyfile" -storepass android -alias "$alias_name" -keypass android -dname "CN=Android Debug,O=Android,C=US" -keyalg RSA -keysize 2048 -validity 10000
    fi
    ;;
  *) echo "Usage: bash android/build.sh [debug|release]" >&2; exit 2 ;;
esac
"$tools/apksigner" sign --ks "$keyfile" --ks-key-alias "$alias_name" --ks-pass "$password" --out "$apk" "$work/aligned.apk"
"$tools/apksigner" verify --verbose "$apk"
"$tools/aapt" dump badging "$apk"

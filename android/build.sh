#!/usr/bin/env bash
set -eu
: "${ANDROID_HOME:?Set ANDROID_HOME ke direktori Android SDK}"
tools="$ANDROID_HOME/build-tools/35.0.0"
platform="$ANDROID_HOME/platforms/android-35/android.jar"
out=dist
work=$(mktemp -d "$out/build.XXXXXX")
mkdir "$work/classes"
javac --release 8 -classpath "$platform" -d "$work/classes" android/Studio.java
"$tools/d8" --lib "$platform" --min-api 24 --output "$work" "$work"/classes/com/fareezcen/umastudio/*.class
"$tools/aapt" package -f -M android/AndroidManifest.xml -S android/res -A dist/assets -I "$platform" -F "$work/raw.apk"
(cd "$work" && "$tools/aapt" add raw.apk classes.dex)
"$tools/zipalign" -f 4 "$work/raw.apk" "$work/aligned.apk"
keyfile="$out/debug.keystore"
if [ ! -f "$keyfile" ]; then
 keytool -genkeypair -keystore "$keyfile" -storepass android -alias androiddebugkey -keypass android -dname "CN=Android Debug,O=Android,C=US" -keyalg RSA -keysize 2048 -validity 10000
fi
apk="$out/UmaStudio-debug.apk"
"$tools/apksigner" sign --ks "$keyfile" --ks-pass pass:android --out "$apk" "$work/aligned.apk"
"$tools/apksigner" verify --verbose "$apk"
"$tools/aapt" dump badging "$apk"

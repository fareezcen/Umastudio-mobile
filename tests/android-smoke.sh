#!/usr/bin/env bash
set -euo pipefail
version=$(node -p 'require("./package.json").version')
package=com.fareezcen.umastudio
adb shell settings put global window_animation_scale 0
adb shell settings put global transition_animation_scale 0
adb shell settings put global animator_duration_scale 0
adb shell wm size 780x1688
adb shell wm density 320
adb shell input keyevent 82
mkdir -p evidence
abi=()
if [[ "${2:-false}" == true ]]; then
  if [[ "$1" == 32 ]]; then processor=armeabi-v7a; else processor=arm64-v8a; fi
  abi=(--abi "$processor")
  adb shell getprop ro.product.cpu.abilist | grep -Fw "$processor"
  curl -fsSL --retry 2 "https://github.com/fareezcen/Umastudio-mobile/releases/download/v0.2.0/UmaStudio-0.2.0-universal.apk" -o previous.apk
  echo "81d6df782ed851c523a955a963b3aff48e9a9bdf97053e2e8965ce9eac1c25ec  previous.apk" | sha256sum -c -
  adb install "${abi[@]}" previous.apk
fi
for variant in "${1}bit" universal; do
  adb install -r "${abi[@]}" "downloads/UmaStudio-$version-$variant.apk"
  adb shell am force-stop "$package"
  adb shell am start -W -n "$package/.Studio"
  sleep 3
  adb shell pidof "$package"
  adb shell dumpsys package "$package" | grep -E 'primaryCpuAbi=|versionName='
  if [[ -n "${processor:-}" ]]; then
    adb shell dumpsys package "$package" | grep -F "primaryCpuAbi=$processor"
  fi
  python3 tests/check-editor.py "$variant"
done

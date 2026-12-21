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
for variant in "${1}bit" universal; do
  adb install -r "downloads/UmaStudio-$version-$variant.apk"
  adb shell am force-stop "$package"
  adb shell am start -W -n "$package/.Studio"
  sleep 3
  adb shell pidof "$package"
  adb shell dumpsys package "$package" | grep -E 'primaryCpuAbi=|versionName='
  python3 tests/check-editor.py "$variant"
done

#!/usr/bin/env bash
set -eu
apk=downloads/UmaStudio-0.1.1.apk
adb install "$apk"
adb shell am start -W -n com.fareezcen.umastudio/.Studio
sleep 8
adb shell pidof com.fareezcen.umastudio
adb shell uiautomator dump /sdcard/window.xml
adb pull /sdcard/window.xml window.xml
python3 - <<'PY'
import xml.etree.ElementTree as et
labels=[a.get(k) for a in et.parse('window.xml').iter('node') for k in ['text','content-desc'] if a.get(k)]
print(labels)
assert 'Lighthouse Island' in labels, 'Startup did not reach the editor'
PY

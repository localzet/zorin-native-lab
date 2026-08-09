#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APK="${1:-$ROOT/app-native/build/zorin-native-lab-v2.0.apk}"
[ -f "$APK" ] || { echo "APK not found: $APK" >&2; exit 2; }
mkdir -p "$ROOT/aosp/devicecore/prebuilt"
cp "$APK" "$ROOT/aosp/devicecore/prebuilt/Zorin-Native-Lab-v2.0.apk"
echo "Synced AOSP prebuilt: $APK"

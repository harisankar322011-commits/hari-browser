#!/usr/bin/env bash
set -euo pipefail

expected_api="${1:-36}"
max_attempts="${2:-90}"
adb_bin="${HARI_ADB:-adb}"
serial="${ANDROID_SERIAL:-emulator-5554}"

if ! [[ "$expected_api" =~ ^[0-9]+$ && "$max_attempts" =~ ^[1-9][0-9]*$ ]]; then
  echo "Usage: $0 [expected-api-level] [max-attempts]" >&2
  exit 2
fi

for ((attempt = 1; attempt <= max_attempts; attempt++)); do
  state="$("$adb_bin" -s "$serial" get-state 2>/dev/null || true)"
  if [[ "$state" == "device" ]]; then
    boot="$("$adb_bin" -s "$serial" shell getprop sys.boot_completed 2>/dev/null | tr -d '\r' || true)"
    api="$("$adb_bin" -s "$serial" shell getprop ro.build.version.sdk 2>/dev/null | tr -d '\r' || true)"
    package_service="$("$adb_bin" -s "$serial" shell service check package 2>/dev/null || true)"
    activity_service="$("$adb_bin" -s "$serial" shell service check activity 2>/dev/null || true)"

    if [[ "$api" =~ ^[0-9]+$ && "$api" != "$expected_api" ]]; then
      echo "Emulator API mismatch: expected $expected_api, received $api" >&2
      exit 1
    fi

    if [[ "$boot" == "1" && "$api" == "$expected_api" ]] &&
       grep -Eq ':[[:space:]]*found[[:space:]]*$' <<<"$package_service" &&
       grep -Eq ':[[:space:]]*found[[:space:]]*$' <<<"$activity_service"; then
      echo "Emulator ready: serial=$serial api=$api package/activity services available"
      exit 0
    fi
  fi
  sleep 2
done

echo "Emulator did not become ready after $max_attempts attempts (serial=$serial, expected_api=$expected_api)." >&2
echo "Last ADB state: ${state:-unavailable}; last boot property: ${boot:-unavailable}; last API: ${api:-unavailable}" >&2
exit 1

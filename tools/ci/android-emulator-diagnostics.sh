#!/usr/bin/env bash
# Collect bounded, non-secret Android emulator diagnostics after CI failures.
set -u

output_file="${1:-android-emulator-diagnostics.txt}"
mkdir -p "$(dirname "$output_file")"
: > "$output_file"

section() { printf '\n## %s\n' "$1" >> "$output_file"; }
record() {
  local label="$1"; shift
  section "$label"
  if [[ "$1" == */* ]]; then
    if [[ ! -x "$1" ]]; then
      printf 'unavailable: executable not found: %s\n' "$1" >> "$output_file"
      return 0
    fi
  elif ! command -v "$1" >/dev/null 2>&1; then
    printf 'unavailable: %s not found\n' "$1" >> "$output_file"
    return 0
  fi
  {
    timeout 8s "$@" 2>&1 || printf '[diagnostic command exited non-zero]\n'
  } | sed -E \
      -e 's/(gh[pousr]_[A-Za-z0-9_]{20,})/[REDACTED_TOKEN]/g' \
      -e 's/(Bearer )[A-Za-z0-9._~+\/-]+/\1[REDACTED]/Ig' \
      -e 's/((password|passwd|token|secret|api[_-]?key)=)[^[:space:]]+/\1[REDACTED]/Ig' \
      >> "$output_file"
}

{
  printf '# Android emulator diagnostics\n'
  printf 'timestamp_utc: %s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  printf 'runner_os: %s\n' "$(uname -srm 2>/dev/null || printf unknown)"
  printf 'android_home_configured: %s\n' "${ANDROID_HOME:+yes}"
  printf 'android_sdk_root_configured: %s\n' "${ANDROID_SDK_ROOT:+yes}"
} >> "$output_file"

emulator_bin="$(command -v emulator 2>/dev/null || true)"
if [[ -z "$emulator_bin" ]]; then
  for sdk_root in "${ANDROID_HOME:-}" "${ANDROID_SDK_ROOT:-}"; do
    if [[ -n "$sdk_root" && -x "$sdk_root/emulator/emulator" ]]; then
      emulator_bin="$sdk_root/emulator/emulator"
      break
    fi
  done
fi

record "ADB device state" adb devices -l
record "ADB server version" adb version
if [[ -n "$emulator_bin" ]]; then
  record "Available AVD definitions" "$emulator_bin" -list-avds
  record "Emulator binary version" "$emulator_bin" -version
else
  section "Available AVD definitions"
  printf 'unavailable: emulator binary not found in PATH or configured Android SDK roots\n' >> "$output_file"
  section "Emulator binary version"
  printf 'unavailable: emulator binary not found in PATH or configured Android SDK roots\n' >> "$output_file"
fi
record "Emulator process IDs" bash -c 'pgrep -x emulator || true; pgrep -x qemu-system-x86_64 || true; pgrep -x qemu-system-x86_64-headless || true'
record "Disk availability" df -h /

if command -v adb >/dev/null 2>&1; then
  section "Selected device boot properties"
  devices="$(adb devices 2>/dev/null | awk 'NR>1 && $2=="device" {print $1}' | head -n 1)"
  if [[ -n "$devices" ]]; then
    for property in sys.boot_completed ro.build.version.sdk qemu.gles; do
      printf '%s: ' "$property" >> "$output_file"
      timeout 5s adb -s "$devices" shell getprop "$property" 2>&1 | head -c 512 >> "$output_file" || true
      printf '\n' >> "$output_file"
    done
  else
    printf 'no online device; device properties skipped\n' >> "$output_file"
  fi
fi

exit 0

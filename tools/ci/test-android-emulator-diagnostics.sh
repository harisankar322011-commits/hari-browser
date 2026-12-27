#!/usr/bin/env bash
set -euo pipefail

script="$(cd "$(dirname "$0")" && pwd)/android-emulator-diagnostics.sh"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

env -u ANDROID_HOME -u ANDROID_SDK_ROOT PATH=/usr/bin:/bin bash "$script" "$tmp/missing/report.txt"
grep -q 'adb not found' "$tmp/missing/report.txt"
grep -q 'emulator binary not found' "$tmp/missing/report.txt"

mkdir -p "$tmp/bin"
cat > "$tmp/bin/adb" <<'ADB'
#!/usr/bin/env bash
if [[ "$1" == devices ]]; then
  printf 'List of devices attached\nemulator-5554 offline\n'
elif [[ "$1" == version ]]; then
  printf 'Android Debug Bridge version test\n'
else
  exit 1
fi
ADB
chmod +x "$tmp/bin/adb"
env -u ANDROID_HOME -u ANDROID_SDK_ROOT PATH="$tmp/bin:/usr/bin:/bin" bash "$script" "$tmp/offline/report.txt"
grep -q 'emulator-5554 offline' "$tmp/offline/report.txt"
grep -q 'emulator binary not found' "$tmp/offline/report.txt"

mkdir -p "$tmp/sdk/emulator"
cat > "$tmp/sdk/emulator/emulator" <<'EMULATOR'
#!/usr/bin/env bash
if [[ "$1" == -list-avds ]]; then
  printf 'test_avd\n'
elif [[ "$1" == -version ]]; then
  printf 'Android emulator test version\n'
else
  exit 1
fi
EMULATOR
chmod +x "$tmp/sdk/emulator/emulator"
ANDROID_HOME="$tmp/sdk" ANDROID_SDK_ROOT="$tmp/sdk" PATH=/usr/bin:/bin bash "$script" "$tmp/sdk/report.txt"
grep -q 'test_avd' "$tmp/sdk/report.txt"
grep -q 'Android emulator test version' "$tmp/sdk/report.txt"

HARI_DIAGNOSTIC_SECRET='must-not-appear' PATH=/usr/bin:/bin bash "$script" "$tmp/redaction/report.txt"
! grep -q 'must-not-appear' "$tmp/redaction/report.txt"

printf '4 diagnostic scenarios passed\n'

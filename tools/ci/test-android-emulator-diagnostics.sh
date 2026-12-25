#!/usr/bin/env bash
set -euo pipefail

script="$(cd "$(dirname "$0")" && pwd)/android-emulator-diagnostics.sh"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

# Missing Android tools must produce a report and a successful diagnostic exit.
PATH=/usr/bin:/bin "$script" "$tmp/missing/report.txt"
grep -q 'adb not found' "$tmp/missing/report.txt"
grep -q 'emulator not found' "$tmp/missing/report.txt"

# Fake an offline ADB device and unavailable emulator executable.
mkdir -p "$tmp/bin"
cat > "$tmp/bin/adb" <<'ADB'
#!/usr/bin/env bash
if [[ "$1" == devices ]]; then
  printf 'List of devices attached\\nemulator-5554 offline\\n'
elif [[ "$1" == version ]]; then
  printf 'Android Debug Bridge version test\\n'
else
  exit 1
fi
ADB
chmod +x "$tmp/bin/adb"
PATH="$tmp/bin:/usr/bin:/bin" "$script" "$tmp/offline/report.txt"
grep -q 'emulator-5554 offline' "$tmp/offline/report.txt"
grep -q 'emulator not found' "$tmp/offline/report.txt"

# Diagnostics must not dump arbitrary environment variables.
HARI_DIAGNOSTIC_SECRET='must-not-appear' PATH=/usr/bin:/bin "$script" "$tmp/redaction/report.txt"
! grep -q 'must-not-appear' "$tmp/redaction/report.txt"

printf '3 diagnostic scenarios passed\\n'

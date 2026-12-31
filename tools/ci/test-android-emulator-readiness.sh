#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "$0")" && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/bin"

cat > "$tmp/bin/adb" <<'ADB'
#!/usr/bin/env bash
shift 2
case "$1" in
  get-state) echo "${HARI_FAKE_STATE:-device}" ;;
  shell)
    case "$2 $3" in
      "getprop sys.boot_completed") echo "${HARI_FAKE_BOOT:-1}" ;;
      "getprop ro.build.version.sdk") echo "${HARI_FAKE_API:-36}" ;;
      "service check package") echo "Service package: ${HARI_FAKE_PACKAGE:-found}" ;;
      "service check activity") echo "Service activity: ${HARI_FAKE_ACTIVITY:-found}" ;;
      *) exit 2 ;;
    esac
    ;;
  *) exit 2 ;;
esac
ADB
chmod +x "$tmp/bin/adb"

HARI_ADB="$tmp/bin/adb" "$root/android-emulator-readiness.sh" 36 1
if HARI_ADB="$tmp/bin/adb" HARI_FAKE_API=35 "$root/android-emulator-readiness.sh" 36 1; then
  echo "Expected API mismatch to fail" >&2
  exit 1
fi
if HARI_ADB="$tmp/bin/adb" HARI_FAKE_PACKAGE=missing "$root/android-emulator-readiness.sh" 36 1; then
  echo "Expected missing package service to fail readiness" >&2
  exit 1
fi
echo "3 emulator readiness scenarios passed"

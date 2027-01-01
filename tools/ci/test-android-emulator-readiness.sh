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
    case "$2" in
      getprop)
        case "$3" in
          sys.boot_completed) echo "${HARI_FAKE_BOOT:-1}" ;;
          ro.build.version.sdk) echo "${HARI_FAKE_API:-36}" ;;
          *) exit 2 ;;
        esac
        ;;
      service)
        case "$3 $4" in
          "check package") echo "Service package: ${HARI_FAKE_PACKAGE:-found}" ;;
          "check activity") echo "Service activity: ${HARI_FAKE_ACTIVITY:-found}" ;;
          *) exit 2 ;;
        esac
        ;;
      *) exit 2 ;;
    esac
    ;;
  *) exit 2 ;;
esac
ADB
chmod +x "$tmp/bin/adb"

HARI_ADB="$tmp/bin/adb" bash "$root/android-emulator-readiness.sh" 36 1
if HARI_ADB="$tmp/bin/adb" HARI_FAKE_API=35 bash "$root/android-emulator-readiness.sh" 36 1; then
  echo "Expected API mismatch to fail" >&2
  exit 1
fi
if HARI_ADB="$tmp/bin/adb" HARI_FAKE_PACKAGE="not found" bash "$root/android-emulator-readiness.sh" 36 1; then
  echo "Expected unavailable package service to fail readiness" >&2
  exit 1
fi
if HARI_ADB="$tmp/bin/adb" HARI_FAKE_ACTIVITY="not found" bash "$root/android-emulator-readiness.sh" 36 1; then
  echo "Expected unavailable activity service to fail readiness" >&2
  exit 1
fi
echo "4 emulator readiness scenarios passed"

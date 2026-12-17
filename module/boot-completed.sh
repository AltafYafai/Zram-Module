#!/system/bin/sh
# Runs once boot has completed (KernelSU and APatch call it directly; on Magisk service.sh does).
# Nothing here may block or fail the boot.

[ "$(getprop sys.boot_completed)" = "1" ] || exit 1

MODPATH=${0%/*}
SKYCTL="$MODPATH/bin/skyctl.sh"

"$SKYCTL" describe >/dev/null 2>&1 || true

if [ -f "$MODPATH/boot-system.sh" ]; then
  # shellcheck source=boot-system.sh
  . "$MODPATH/boot-system.sh"
fi

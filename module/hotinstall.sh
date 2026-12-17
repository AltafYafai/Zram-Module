#!/system/bin/sh
# Run by a hot-install capable metamodule right after installation (see customize.sh).
MODPATH=${0%/*}

sh "$MODPATH/service.sh" >/dev/null 2>&1
sh "$MODPATH/boot-completed.sh" >/dev/null 2>&1 &

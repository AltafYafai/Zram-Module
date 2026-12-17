#!/system/bin/sh
# Runs when the root manager removes the module (not on updates).

MODDIR=${0%/*}
# shellcheck source=identity.sh
. "$MODDIR/identity.sh" || exit 1
MODULE_ID=$(sky_module_id "$MODDIR") || exit 1
DATA_ROOT="/data/adb/$MODULE_ID"

rm -rf "$DATA_ROOT"

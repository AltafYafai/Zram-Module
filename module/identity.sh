# shellcheck shell=sh

sky_module_id() (
  id=$(sed -n 's/^id=//p' "$1/module.prop") || exit 1
  case "$id" in zram-module) ;; *) exit 1 ;; esac
  case "${1##*/}" in
    zram-module) [ "${1##*/}" = "$id" ] || exit 1 ;;
  esac
  printf '%s\n' "$id"
)

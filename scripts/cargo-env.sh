#!/usr/bin/env bash
set -euo pipefail

if [[ "$(uname -s)" == "Darwin" ]] && command -v brew >/dev/null 2>&1; then
  EXTRA_PC=""
  for formula in icu4c@78 icu4c openssl@3; do
    if prefix="$(brew --prefix "$formula" 2>/dev/null)" && [[ -d "$prefix/lib/pkgconfig" ]]; then
      EXTRA_PC="${EXTRA_PC:+$EXTRA_PC:}$prefix/lib/pkgconfig"
    fi
  done
  if [[ -n "$EXTRA_PC" ]]; then
    export PKG_CONFIG_PATH="${EXTRA_PC}${PKG_CONFIG_PATH:+:$PKG_CONFIG_PATH}"
  fi
fi

exec cargo "$@"

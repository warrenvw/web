#!/usr/bin/env bash
# Rebuilds site/ whenever a file in public/ is saved.
# Requires watchexec: brew install watchexec
set -euo pipefail
cd "$(dirname "$0")"

if ! command -v watchexec >/dev/null; then
  echo "watchexec not found. Install it with: brew install watchexec" >&2
  exit 1
fi

exec watchexec --clear --debounce 300ms -w public ./build.sh

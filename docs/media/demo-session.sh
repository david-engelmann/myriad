#!/usr/bin/env bash
# Recorded terminal demo session for myriad.
set -u

type_command() {
  printf '\033[1;33m$\033[0m '
  local text="$1" i
  for ((i = 0; i < ${#text}; i++)); do
    printf '%s' "${text:i:1}"
    sleep 0.03
  done
  sleep 0.4
  printf '\n'
}

run() {
  type_command "$1"
  local rc=0
  eval "$1" || rc=$?
  if [ "$rc" -ne 0 ]; then
    exit "$rc"
  fi
  sleep "${2:-2}"
}

cd "$(dirname "$0")/../.."
command -v myriad >/dev/null || { echo "myriad is not on PATH" >&2; exit 2; }

run 'myriad check examples/winter-ferry.json' 2
run 'myriad claims examples/winter-ferry-claims.json' 3
run 'clear' 0
run 'myriad standing examples/winter-spring-summer-lineage.json' 4

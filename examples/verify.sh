#!/usr/bin/env bash
# Rerun every recorded example reading and compare it byte for byte
# with the committed golden file beside its input.
#
# Run from the root of a clone after building the binary.
#   cargo build --release
#   bash examples/verify.sh
#
# Set MYRIAD to point at another binary.
set -u -o pipefail
cd "$(dirname "$0")/.."
bin="${MYRIAD:-./target/release/myriad}"
if [ ! -x "$bin" ]; then
  echo "no binary at $bin, run cargo build --release first" >&2
  exit 2
fi

checked=0
failed=0

check() {
  golden="examples/$1"
  shift
  checked=$((checked + 1))
  if "$bin" "$@" | cmp -s - "$golden"; then
    echo "ok   $golden"
  else
    failed=$((failed + 1))
    echo "FAIL $golden (myriad $*)"
  fi
}

check winter-ferry-map.txt map examples/winter-ferry.json
check winter-ferry-claims-map.txt map examples/winter-ferry-claims.json
check winter-ferry-claims-listing.txt claims examples/winter-ferry-claims.json
check winter-ferry-claims-census.txt census examples/winter-ferry-claims.json
check winter-atlas.txt atlas examples/winter-atlas.json
check winter-atlas-index.txt index examples/winter-atlas.json
check winter-spring-changelog.txt changelog examples/winter-atlas.json examples/spring-atlas.json

# Each chain golden is named <chain>-<command>.txt beside <chain>-lineage.json.
for input in examples/*-lineage.json; do
  chain="$(basename "$input" -lineage.json)"
  for golden in examples/"$chain"-*.txt; do
    command="${golden#examples/"$chain"-}"
    command="${command%.txt}"
    check "$(basename "$golden")" "$command" "$input"
  done
done

echo "$checked checked, $failed failed"
[ "$failed" -eq 0 ]

#!/usr/bin/env bash
set -u -o pipefail
cd "$(dirname "$0")/.."

if [ -n "${MYRIAD:-}" ]; then
  bin="${MYRIAD}"
  if [ ! -x "$bin" ]; then
    echo "explicit MYRIAD binary is not executable at $bin" >&2
    exit 2
  fi
else
  target_dir="${CARGO_TARGET_DIR:-./target}"
  rel_dir="$target_dir/release"
  if [ -n "${CARGO_BUILD_TARGET:-}" ]; then
    rel_dir="$target_dir/$CARGO_BUILD_TARGET/release"
  fi
  if [ -x "$rel_dir/myriad" ]; then
    bin="$rel_dir/myriad"
  elif [ -x "$rel_dir/myriad.exe" ]; then
    bin="$rel_dir/myriad.exe"
  elif command -v myriad >/dev/null 2>&1; then
    bin="$(command -v myriad)"
  else
    cargo build --release --locked --bin myriad || exit 2
    if [ -x "$rel_dir/myriad" ]; then
      bin="$rel_dir/myriad"
    elif [ -x "$rel_dir/myriad.exe" ]; then
      bin="$rel_dir/myriad.exe"
    else
      echo "no binary built at $rel_dir/myriad" >&2
      exit 2
    fi
  fi
fi
checked=0
failed=0

check() {
  golden="examples/$1"
  shift
  checked=$((checked + 1))
  if "$bin" "$@" | cmp -s - "$golden"; then
    :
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

for input in examples/*-lineage.json; do
  chain="$(basename "$input" -lineage.json)"
  for golden in examples/"$chain"-*.txt; do
    [ -f "$golden" ] || continue
    command="${golden#examples/"$chain"-}"
    command="${command%.txt}"
    check "$(basename "$golden")" "$command" "$input"
  done
done

echo "$checked checked, $failed failed"
[ "$checked" -eq 57 ] && [ "$failed" -eq 0 ]

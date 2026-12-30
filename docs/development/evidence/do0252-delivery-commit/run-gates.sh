#!/usr/bin/env bash
# DO025.2 delivery gate run (exact tree being committed).
set -uo pipefail
cd "$(dirname "$0")/../../../.."
L=docs/development/evidence/do0252-delivery-commit/logs
: > docs/development/evidence/do0252-delivery-commit/gates.tsv
run () {
  name="$1"; shift
  start=$(date -u +%Y-%m-%dT%H:%M:%SZ)
  { echo "\$ $*"; "$@"; } > "$L/$name.log" 2>&1
  code=$?
  end=$(date -u +%Y-%m-%dT%H:%M:%SZ)
  printf '%s\t%s\t%s\t%s\n' "$name" "$start" "$end" "$code" >> docs/development/evidence/do0252-delivery-commit/gates.tsv
  echo "[$code] $name"
}
run 01-fmt cargo fmt --all -- --check
run 02-clippy cargo clippy --workspace --all-targets -- -D warnings
run 02b-clippy-test-support cargo clippy --workspace --all-targets --features ec-cli/test-support -- -D warnings
run 03-test-ordinary cargo test --workspace
run 04-test-support cargo test --workspace --features ec-cli/test-support
run 05-build cargo build --workspace
run 06-sanitizers bash scripts/sanitizers.sh
echo DONE

#!/usr/bin/env bash
# Re-check the DO025.2 publication evidence bundle.
#
# Fails on local-integrity regressions: missing commits, changed implementation
# bytes, or tampered evidence files. The remote head is reported but not treated
# as a failure, because it legitimately changes when the owner publishes.

set -euo pipefail

root=$(git rev-parse --show-toplevel)
cd "$root"

bundle=docs/development/evidence/do0252-publication-verification
base=57c489ff6d8dd98120cd7f0f385ad8bf89831c16
impl=bfe4020c3af2d5a48429f5088363c66904cf2f10
status=0

check() {
  local label=$1
  shift
  if "$@"; then
    printf 'ok   %s\n' "$label"
  else
    printf 'FAIL %s\n' "$label"
    status=1
  fi
}

check "baseline $base is an ancestor of HEAD" \
  git merge-base --is-ancestor "$base" HEAD
check "implementation $impl is an ancestor of HEAD" \
  git merge-base --is-ancestor "$impl" HEAD

check "evidence bundle hashes" \
  shasum -a 256 -c "$bundle/SHA256SUMS"

while read -r want path; do
  got=$(shasum -a 256 "$path" | cut -d' ' -f1)
  check "implementation hash $path" test "$got" = "$want"
done <<'EOF'
006e796fa0998b137dd7f917d276a3b52ff372a6a1fe21b2ba02034bd321594c  compiler/fslock/src/lib.rs
c3d968181131aa55baeb209e8adcd4c27abb545408ffc0882504e116c227d3ec  compiler/cli/src/driver.rs
39618d6d383624efbbd90cdbe9bf5a922e93f07b3f84cd975b7021f9d7277977  compiler/cli/tests/separate_compilation.rs
435dc3ee066f6bfe663123d8d2dee923b17f905fbbe98141096bdf54e9ab8c95  compiler/cli/tests/publication_safety.rs
7ed80501296ca97a2686cc7af7cda230c21d3bea45eac07b04d5f6e49decf4d2  scripts/sanitizers.sh
EOF

remote=$(git ls-remote origin refs/heads/feature/do025-separate-compilation | cut -f1)
printf 'info remote head: %s\n' "$remote"
if [ "$remote" = "$impl" ]; then
  printf 'info publication: bfe4020 is published; collect exact-commit CI\n'
else
  printf 'info publication: still unpublished; owner push required\n'
fi

exit "$status"

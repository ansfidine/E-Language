#!/bin/sh
# DO025.2 review package self-check.
# Run from the project root: sh docs/development/evidence/do0252-final-closure/review-package/verify-package.sh
#
# This script changes nothing. It re-checks the two properties the review needs:
#   1. every retained byte still hashes to the recorded value;
#   2. the diff files exactly describe the current (uncommitted) tree.
# Step 3 only works while the Phase 2 changes are still uncommitted; after an
# authorised commit it is expected to report failure and can be skipped.

set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../../../../.." && pwd)
PKG="$ROOT/docs/development/evidence/do0252-final-closure/review-package"
EVIDENCE="$ROOT/docs/development/evidence/do0252-final-closure"

if command -v shasum >/dev/null 2>&1; then
    SHA="shasum -a 256"
else
    SHA="sha256sum"
fi

echo "1/3 evidence checksums"
cd "$ROOT"
$SHA -c "$EVIDENCE/SHA256SUMS"

echo "2/3 package checksums"
$SHA -c "$PKG/SHA256SUMS"

echo "3/3 diff describes the working tree"
git apply --reverse --check "$PKG/01-phase2-tracked.diff"
git apply --reverse --check "$PKG/02-phase2-new-files.diff"

echo "review package: all checks passed"

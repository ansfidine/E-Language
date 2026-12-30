#!/bin/sh
# DO025.2 final closure — reproducible local quality-gate evidence.
#
# Records, for every mandatory gate: the exact command, start/end UTC time,
# duration, exit status and the complete raw output. Run from the repository
# root on the accepted baseline plus the DO025.2 corrective changes.
set -u

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../../../.." && pwd)
cd "$ROOT" || exit 1
EVIDENCE="$ROOT/docs/development/evidence/do0252-final-closure"
mkdir -p "$EVIDENCE"

record() {
    # record <log name> <command...>
    name=$1
    shift
    log="$EVIDENCE/$name.log"
    started=$(date -u '+%Y-%m-%dT%H:%M:%SZ')
    start_s=$(date +%s)
    echo "\$ $*" >"$log"
    echo "# started $started" >>"$log"
    "$@" >>"$log" 2>&1
    status=$?
    end_s=$(date +%s)
    finished=$(date -u '+%Y-%m-%dT%H:%M:%SZ')
    echo "# finished $finished duration=$((end_s - start_s))s exit=$status" >>"$log"
    printf '%s\t%s\t%s\t%s\n' "$name" "$started" "$finished" "$status" >>"$EVIDENCE/gates.tsv"
    echo "[$status] $name ($((end_s - start_s))s)"
    return 0
}

: >"$EVIDENCE/gates.tsv"

record 01-fmt cargo fmt --all -- --check
record 02-clippy cargo clippy --workspace --all-targets -- -D warnings
record 02b-clippy-test-support cargo clippy --workspace --all-targets --features ec-cli/test-support -- -D warnings
record 03-test-ordinary cargo test --workspace
record 04-test-support cargo test --workspace --features ec-cli/test-support
record 05-build cargo build --workspace
record 05b-build-release cargo build --workspace --release
record 06-sanitizers bash scripts/sanitizers.sh
record 07-c17-strict cargo test --workspace --test c17_references
record 08-publication-safety cargo test -p ec-cli --features ec-cli/test-support --test publication_safety
record 09-separate-compilation cargo test -p ec-cli --features ec-cli/test-support --test separate_compilation

echo "--- gate summary ---"
cat "$EVIDENCE/gates.tsv"

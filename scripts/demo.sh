#!/usr/bin/env bash
set -euo pipefail

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
CANON=${CANON_BIN:-"$ROOT/target/release/canon"}
if [[ ! -x "$CANON" ]]; then
  CANON="cargo run --quiet --manifest-path $ROOT/Cargo.toml --"
fi
TMP=$(mktemp -d "${TMPDIR:-/tmp}/canon-demo.XXXXXX")
trap 'rm -rf "$TMP"' EXIT

printf '\n== Canon full-context demo ==\n'
printf '\n-- source inventory --\n'
eval "$CANON --project $ROOT/examples/book context"
printf '\n-- planted callback in chapter 1 --\n'
grep -n -A2 -B1 'knock' "$ROOT/examples/book/manuscript/0001.md"
printf '\n-- compiled manuscript --\n'
eval "$CANON --project $ROOT/examples/book compile --output $TMP/book.md"
printf 'Compiled %s characters\n' "$(wc -m < "$TMP/book.md")"
printf '\n-- document set --\n'
eval "$CANON generate --sources $ROOT/examples/records --output $TMP/records.md --task 'Summarize the rules, preserve exceptions, and cite each source.'" 2>/dev/null || true
if [[ -f "$TMP/records.md" ]]; then
  printf 'Document report created at %s\n' "$TMP/records.md"
  sed -n '1,18p' "$TMP/records.md"
else
  printf 'Document generation skipped in static mode. Set SUBQ_API_KEY and RUN_MODEL=1 to enable it.\n'
fi

if [[ "${RUN_MODEL:-0}" == 1 ]]; then
  printf '\n-- Savant-backed writing --\n'
  WORK="$TMP/book"
  cp -R "$ROOT/examples/book" "$WORK"
  eval "$CANON --project $WORK write --task 'Write the next chapter and pay off the opening knock.'"
  eval "$CANON --project $WORK audit"
  printf '\nNew draft and certificate:\n'
  find "$WORK/manuscript" "$WORK/reports" -type f -newer "$WORK/canon.toml" -print | sort
fi

#!/usr/bin/env bash
set -euo pipefail

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$ROOT"
bin=${CANON_BIN:-"$ROOT/target/release/canon"}
if [[ ! -x "$bin" ]]; then
  printf 'Build first with cargo build --release --locked or set CANON_BIN.\n' >&2
  exit 1
fi
tmp=$(mktemp -d "${TMPDIR:-/tmp}/canon-demo.XXXXXX")
trap 'rm -rf -- "$tmp"' EXIT

echo '== The Last Crossing · full context =='
"$bin" -p examples/book context
"$bin" -p examples/book compile --output "$tmp/book.md"
cat examples/book/manuscript/0001.md

if [[ ${RUN_MODEL:-0} == 1 ]]; then
  cp -R examples/book "$tmp/book"
  "$bin" -p "$tmp/book" write --task "Reveal who is at the door through a callback from the opening scene."
  "$bin" -p "$tmp/book" audit
  "$bin" generate --sources examples/records --output "$tmp/report.md"
  cat "$tmp/book/manuscript/0028.md" "$tmp/book/reports/"*.md
  report="$tmp/report.md"
else
  echo '== Saved Savant run · offline playback =='
  for file in examples/results/{0028,0028-1,audit-1}.md; do
    cat "$file"
    printf '\n\n'
  done
  report=examples/results/report.md
fi
printf '\n== Document comparison ==\n'
sed -n '1,25p' "$report"

# Canon

**The writer that goes the distance — holds the entire manuscript and bible in one context, and writes what cannot contradict it.**

Contest entry (SubQ Contextmaxxing, deadline 2026-12-15 11:59pm PT) — targeting **Best Document Intelligence** ($5,000: half cash / half credits), with Grand Prize ($20,000) spectacle eligibility.

## The idea in one line

Load the whole book — every chapter draft, the world bible, character sheets, style notes — into a single Savant request, then write the next chapter with a consistency certificate: every factual claim traced to the exact place in the manuscript that backs it.

## Why big context is the mechanism, not a trick

Novel coherence is the textbook whole-argument task: foreshadowing planted in chapter 1 pays off in chapter 28; a character's voice, injuries, debts, and timelines must not drift. Chunking and RAG pipelines can lose the details that contradict. Canon keeps the source material visible in one request, then verifies claims and conflicts against exact local quotations in its certificate.

## What this repo is (and is not)

- **Is:** an open, distilled sibling built for the contest — a standalone Rust CLI/TUI, full-context packer, writer, continuity checker, and sample projects.
- **Is not:** the author's private book-writer program, which stays closed. This repo contains none of its code.

## Demo script

1. Token counter: `manuscript + bible = N tokens, one request`
2. The planted callback: chapter 28's payoff honouring chapter 1's throwaway line — visible on screen
3. Next-chapter draft + consistency certificate (claim → manuscript source)
4. Continuity audit mode: existing chapters checked against the bible; contradictions cited

## Generalisation (the Document lane pitch)

The same engine serves any long-form text that must not contradict its record: manuals, game bibles, worldbuilding docs, regulatory filings. The book is the demo because payoff-at-distance is the most legible proof.

## Entry checklist

- [x] Smoke test: Savant fiction quality + manuscript token count
- [x] Packer: manuscript+bible → single request
- [x] Continuity checker + certificate output
- [x] Next-chapter generation demo
- [x] Public repo with Savant's role documented
- [ ] Demo video/screenshots and X post tagging @subquadratic `#BuiltWithSavant #contest`
- [ ] Entry form at subq.ai/contextmax — fields: full name, email, X handle, country of residence, X post link, repo link, team members, 18+ confirmation + rules agreement. Entry counts only when post AND form both in. Deadline 2026-12-15 11:59pm PT

## Rules facts (verified 2026-12-12, subq.ai/contextmax/rules)

- Max 3 entries per person/team; each a different project, own X post + own form; one prize per entry
- Meaningful Savant use for the core long-context work required; other models allowed alongside
- Code public (any license) until winners announced (week of 2026-12-21)
- Prizes half cash / half SubQ API credits

## Running Canon

Canon is a standalone Rust application. It does not require Pi. Pi's local SubQ configuration is used as a convenience when `~/.config/subq/key` exists. You can also set `SUBQ_API_KEY` explicitly.

```bash
cargo run -- init examples/my-book --author "Your name" --concept "A lighthouse keeper finds a map in the fog"
cargo run -- --project examples/my-book context
cargo run -- --project examples/my-book write --chapters 1 --task "Open with the first discovery"
cargo run -- --project examples/my-book audit
cargo run -- --project examples/my-book compile --output examples/my-book/book.md
cargo run -- --project examples/my-book generate --sources examples/records --output examples/records/report.md
cargo run
```

The last command opens the TUI. The CLI and TUI share the same engine. Canon sends the complete project context to Savant, drafts the requested work, checks source quotations locally, and saves a draft with a continuity report. A failed citation is treated as a failed review rather than silently presented as evidence.

Run the complete walkthrough with:

```bash
./scripts/demo.sh
RUN_MODEL=1 ./scripts/demo.sh
```

The first command stays local. The second command uses Savant when `SUBQ_API_KEY` or `~/.config/subq/key` is available.

Try the included demos without making a model request.

```bash
cargo run -- --project examples/book context
cargo run -- --project examples/book compile --output /tmp/canon-book.md
cargo test --release
```

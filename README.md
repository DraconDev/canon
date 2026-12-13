# Canon

**A standalone Rust auto-writer that keeps the full manuscript in view and checks each new chapter against the originals.**

Install with `cargo install --path . --locked` and launch with `canon`. Use `canon -p examples/book` to open the sample directly.

Contest entry (SubQ Contextmaxxing, deadline 2026-12-15 11:59pm PT) — targeting **Best Document Intelligence** ($5,000: half cash / half credits), with Grand Prize ($20,000) spectacle eligibility.

## The idea in one line

Canon sends the full text of `canon.toml` and the visible Markdown and text files in `manuscript/`, `bible/` and `documents/` to Savant on each drafting and review pass. Keep numbered chapters in sequence starting at `0001.md`. Each accepted chapter becomes part of the next request. Run `write` again to continue. Existing outputs are protected.

Savant flags possible contradictions. Canon checks each returned quotation against the named file, records its line number, and retries a conflicting draft once. Reviews can miss details or misinterpret a passage. The offline token estimate uses four characters per token. Live requests report provider usage. The 27 short scenes demonstrate the workflow at small scale.

Canon is independent of Pi and contains no private AI Auto Writer code.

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

Canon is a standalone Rust application. The browser workspace is the primary interface for reading and editing text. Canon launches it in an app-style Chromium webview window. It does not require Pi. Pi's local SubQ configuration is used as a convenience when `~/.config/subq/key` exists. You can also set `SUBQ_API_KEY` explicitly.

```bash
cargo run -- init examples/my-book --author "Your name" --concept "A lighthouse keeper finds a map in the fog"
cargo run -- --project examples/my-book context
cargo run -- --project examples/my-book write --chapters 1 --task "Open with the first discovery"
cargo run -- --project examples/my-book audit
cargo run -- --project examples/my-book compile --output examples/my-book/book.md
cargo run -- generate --sources examples/records --output report.md
cargo run
```

The last command starts the web workspace at `http://127.0.0.1:3000`. The default binary launches an app-style Chromium webview and owns the local server until the window closes. `canon serve` keeps the server attached to your browser. Canon sends the complete project context to Savant, drafts the requested work, checks source quotations locally, and saves a draft with a continuity report. A failed citation is treated as a failed review rather than silently presented as evidence.

Run the complete walkthrough with:

```bash
cargo build --release --locked
./scripts/demo.sh
RUN_MODEL=1 ./scripts/demo.sh
```

After building, the default demo runs offline and displays saved outputs from `examples/results/`. The `RUN_MODEL=1` demo sends the sample files to Savant and discards temporary outputs afterwards. It works when `SUBQ_API_KEY` or `~/.config/subq/key` is available.

Try the included demos without making a model request.

```bash
cargo run -- --project examples/book context
cargo run -- --project examples/book compile --output /tmp/canon-book.md
cargo test --release
```

### Browser workspace

Start Canon from an initialized project and open the printed local URL.

```bash
cargo install --path . --locked
canon --project examples/book
# or serve the webview to a browser yourself
canon --project examples/book serve --port 3000
```

The default launch opens a desktop webview window. The workspace has a file navigator, manuscript editor, save action, full-context writing action, continuity audit, project context statistics, and activity log. It only exposes the project's `manuscript/`, `bible/`, and `documents/` folders to the browser. The Rust process owns the local server and closes it when the webview exits.

# Canon

**A standalone Rust auto-writer that keeps the full manuscript in view and checks each new chapter against the originals.**

![Canon full-context studio overview](docs/canon-thumb.png)

On Linux, run `./scripts/workspace install` once, then open **Canon** from the application menu or run `canon`.

Contest entry (SubQ Contextmaxxing, deadline 2026-12-15 11:59pm PT) — targeting **Best Document Intelligence** ($5,000: half cash / half credits), with Grand Prize ($20,000) spectacle eligibility.

## The idea in one line

Canon sends the full text of `canon.toml` and the visible Markdown and text files in `manuscript/`, `bible/` and `documents/` to Savant on each drafting and review pass. Keep numbered chapters in sequence starting at `0001.md`. Each accepted chapter becomes part of the next request. Run `write` again to continue. Existing outputs are protected.

Savant flags possible contradictions. Canon checks each returned quotation against the named file, records its line number, and retries a conflicting draft or malformed review up to twice. Reviews can miss details or misinterpret a passage. The offline token estimate uses four characters per token. Live requests report provider usage. The repository includes both a compact 27-scene demo (`examples/book`) and a 3-volume, 20-chapter, 2.55M-token series (`examples/million-context`) built over 14 complete public-domain novels.

## Multi-volume series & live 2.55M-token proof (`examples/million-context`)

`canon.toml` supports optional `[[volumes]]` blocks (`title`, optional `subtitle`, `start_chapter`, optional `end_chapter`). When configured, Canon groups chapters by volume in the web studio sidebar, shows the active volume in the editor header, passes volume context into `write` and `audit` prompts, and emits volume headings in `canon compile`.

In `examples/million-context` (*The Archive of Returning Names*):

- **Corpus & project context:** 14 complete public-domain novels in `documents/` (**1,594,675 words**), plus `canon.toml`, `bible/brief.md`, `bible/volume-2.md`, `bible/volume-3.md`, and 20 chapters — **38 source files · 9,214,114 characters · ~2,303,529 source tokens (estimate)**.
- **Volume I (`Volume I: The Archive of Returning Names`, chapters 1–10):** `manuscript/0001.md`–`0010.md` (**15,291 words**).
- **Volume II (`Volume II: The Unrestored Enclosures`, chapters 11–14):** `manuscript/0011.md`–`0014.md` (**5,987 words**), closing Volume I’s remaining torn-page register entries and unrestored enclosures against previously unused novels (*Crime and Punishment*, *Jane Eyre*, *Frankenstein*, *Adventures of Huckleberry Finn*).
- **Volume III (`Volume III: The Remaining Witnesses`, chapters 15–20):** `manuscript/0015.md`–`0020.md` (**9,027 words**; **30,305 words** total across all 20 chapters), integrating the remaining novels (*War of the Worlds*, *Alice’s Adventures in Wonderland*, *Tom Sawyer*, *Sherlock Holmes*, *Metamorphosis*, *Moby-Dick*, *Pride and Prejudice*, *The Time Machine*) through the Old Bailey trial and 414-volume catalogue finale.
- **Observed live `subq-savant-1.4` runs (`examples/million-context/run.log`):** **168** recorded API calls spanning **2,502,502** to **2,550,982 peak input tokens** per request (**425,410,917** total input tokens, **1,284,446** total output tokens), producing **37 report files** in `examples/million-context/reports/`, including `audit-8.md` (**2,550,850 input tokens**, **0 possible conflicts** across all 20 chapters, 3 bibles, and 14 novels) and `cross-volume-report.md` + `cross-volume-report.review.md`.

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

Canon runs in your default browser. The Rust server supplies the editor and project API. The persistent Linux launcher uses systemd user services, curl and xdg-open.

```bash
./scripts/workspace install
./scripts/workspace
```

The installer creates a writable copy of the example in `~/.local/share/canon/last-crossing` on first use. It starts a user service at [127.0.0.1:43127](http://127.0.0.1:43127) that stays up after the tab closes and starts again at login. The application menu shortcut opens that URL in your browser. The service is local to this computer and has no user accounts.

- Edit `web/index.html` and press Ctrl+R after saving your manuscript. The service reads the page from this checkout on every refresh.
- After Rust changes, rerun `./scripts/workspace install` to rebuild and restart. Existing books are preserved.
- Run `./scripts/workspace stop` to disable the background service. The shortcut can start it again.
- Use `canon -p PATH` for a browser tab on any initialized book. Inside a book directory, `canon` opens that book; from the repository root (`cargo run`), Canon opens `examples/million-context`. These projects run their own server until you press Ctrl+C.
- Click any cited `path:line` badge inside a continuity report to jump straight to that passage in the source text or chapter.
- Use `canon -p PATH serve --port 3000` for a browser at `http://127.0.0.1:3000`.

Generation runs are durable and reconnect across browser reloads via `GET /api/runs`. Each run gets an ID, progress log, terminal status, output path, and a record under `.canon/runs/`, so a long report or chapter batch can finish without keeping a browser request open.

The browser workspace is generation-first. Use the Generation studio for chapters, source-grounded reports, and continuity audits, then review the resulting artifacts in place. Chapters and reports are presented as read-only outputs so the workflow stays focused on producing and checking long documents. Reading works offline. Writing and auditing send the full project to Savant using `SUBQ_API_KEY` or `~/.config/subq/key`. The service uses its own environment.

### CLI plus browser workflow

Use the terminal as the automation surface and keep the browser open as the review surface. Both point at the same project directory.

```bash
# Terminal 1 · browser view
canon -p examples/tide-ledger

# Terminal 2 · automated generation
canon -p examples/tide-ledger write --chapters 1 --task "Continue the current arc"
canon -p examples/tide-ledger audit
canon generate --sources examples/records --output /tmp/policy-report.md
```

The browser polls the project every few seconds. New chapters, reports, word counts, and audit results appear without restarting the page. While the CLI is running, the browser shows a live CLI activity state and its latest stage. The CLI remains suitable for scripts and scheduled runs, while the browser remains the place to inspect generated artifacts.

### Automation

```bash
canon init my-book --author "Your name" --concept "A lighthouse keeper finds a map in the fog"
canon -p my-book context
canon -p my-book write --chapters 1 --task "Open with the first discovery"
canon -p my-book audit
canon -p my-book compile --output my-book/book.md
canon generate --sources examples/records --output report.md
```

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
cargo run -- --project examples/million-context context
cargo run -- --project examples/million-context compile --output /tmp/canon-multivolume.md
cargo test --release
```

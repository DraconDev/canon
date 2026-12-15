# Canon

**A standalone Rust full-context book and document studio powered by SubQ Savant 1.4.**

![Canon full-context studio overview](docs/canon-thumb.png)

Built in pure Rust (`axum` + single-file embedded UI) for long-context document intelligence and multi-volume fiction ([SubQ Contextmaxxing](https://subq.ai/contextmax)).

## Try it in 30 seconds (Linux, macOS, Windows)

```bash
git clone https://github.com/DraconDev/canon.git
cd canon
cargo run
```

`cargo run` launches the local browser workspace across all five bundled examples (`examples/million-context`, `examples/million-context-1m`, `examples/tide-ledger`, `examples/long-series`, `examples/book`). Reading, inspecting citations, and compiling work completely offline.

To batch-draft new chapters, generate reports, or run audits with `subq-savant-1.4`:

```bash
export SUBQ_API_KEY="your-key-here"   # or save it to ~/.config/subq/key
```

Then click **+ New book** in the Library Hub (or run `canon init my-book --concept "..."`) to launch your first project.

## How it works

Canon sends the complete text of `canon.toml` and all visible Markdown and text files inside `manuscript/`, `bible/`, and `documents/` verbatim to `subq-savant-1.4` on every drafting, audit, and report pass. There is no RAG, no vector chunking, and no lossy summarization.

- **Unattended multi-chapter & full-book batch runs:** Draft whole arcs or volumes in one go (`canon write --chapters 10` or batch presets `1 / 5 / 10 / 20`, up to `50` chapters per run in the web studio). Each accepted chapter is saved and fed straight back into the full verbatim context for the next chapter automatically.

- **Exact continuity verification:** Every claim returned by Savant must quote a passage that actually appears in the cited project file. Canon validates each quotation locally in Rust, resolves its `path:line` badge, and retries conflicting drafts or malformed JSON reviews up to two times before saving.
- **Document Intelligence (`canon generate`):** Reconciles multi-document records (such as policy handbooks, later amendments, and committee minutes in `examples/records`) into cited reports and locally checked review certificates.
- **Multi-volume studio & Library Hub:** Optional `[[volumes]]` ranges in `canon.toml` group chapters by volume, inject active-volume boundaries into `write` and `audit` prompts, and emit volume headings in `canon compile`.
- **Durable background runs & strict path safety:** Long multi-million-token jobs run in the background under `.canon/runs/`, reconnect cleanly across browser reloads, reject symlinks and path traversal outside project folders, and prevent concurrent writes per project.

## Verified proofs in this repository

### 1. Multi-volume 2.55M-token series (`examples/million-context`, *The Archive of Returning Names*)

- **Full verbatim corpus:** 14 complete public-domain novels in `documents/` (**1,594,675 words**) plus `canon.toml`, `bible/brief.md`, `bible/volume-2.md`, `bible/volume-3.md`, and 20 chapters (**38 source files · 9,214,114 characters · ~2,303,529 source tokens estimated**).
- **Volume I (`manuscript/0001.md`–`0010.md`):** 10 chapters, **15,291 words**.
- **Volume II (`manuscript/0011.md`–`0014.md`, *The Unrestored Enclosures*):** 4 chapters, **5,987 words**, integrating *Crime and Punishment*, *Jane Eyre*, *Frankenstein*, and *Adventures of Huckleberry Finn*.
- **Volume III (`manuscript/0015.md`–`0020.md`, *The Remaining Witnesses*):** 6 chapters, **9,027 words** (**30,305 words** total across 20 chapters), weaving in the remaining novels through the Old Bailey trial and 414-volume catalogue finale.
- **Live `subq-savant-1.4` run telemetry (`examples/million-context/run.log`):** **168** recorded API calls spanning **2,502,502** to **2,550,982 peak input tokens** per request (**425,410,917** total input tokens, **1,284,446** total output tokens) and **37 report files**, concluding with `reports/audit-8.md` (**2,550,850 input tokens**, **0 possible conflicts** across all 20 chapters, 3 bibles, and 14 novels) plus `reports/cross-volume-report.md` and `reports/cross-volume-report.review.md`.

### 2. Document reconciliation (`examples/records` & `examples/results/report.md`)

`canon generate --sources examples/records --output report.md` compares primary documents directly against later overrides and minutes (`01-handbook.md`, `02-amendment.txt`, `03-minutes.md`), resolving conflicting return-desk schedules and failed renewal votes with clickable `path:line` evidence.

## Screenshots

| Library Hub | Citation Audit (`2.55M` input tokens) |
|---|---|
| ![Canon Library Hub](docs/canon-hub.png) | ![Canon Audit View](docs/canon-audit.png) |

Click any `path:line` badge inside a continuity report (for example `documents/time-machine.txt:3200` in `reports/audit-8.md`) to jump straight to that line in the source text and jump back in one click.

## Running Canon

Canon launches a local browser workspace served by Rust.

- Run `canon -p PATH` (or `cargo r` from the repository root) to open any initialized project in your browser.
- Run `canon -p PATH serve --port 3000` to serve at a custom port without opening a tab.
- **Optional Linux desktop service:** Install a persistent user service (`http://127.0.0.1:43127`, seeded on first run at `~/.local/share/canon/last-crossing`) and application shortcut with:

```bash
./scripts/workspace install
./scripts/workspace
```

- Run `./scripts/workspace stop` to stop the background user service.
- Generation and continuity auditing call `https://api.subq.ai/v1/chat/completions` (`subq-savant-1.4`) using `SUBQ_API_KEY` or `~/.config/subq/key` (override model with `CANON_MODEL`).

### CLI and browser workflow

Run automated CLI pipelines while inspecting results live in the browser:

```bash
# Terminal 1: open studio UI
canon -p examples/tide-ledger

# Terminal 2: run autonomous batch generation and audits against the same directory
canon -p examples/tide-ledger context
canon -p examples/tide-ledger write --chapters 5 --task "Draft the next five connected chapters through the ledger hearing"
canon -p examples/tide-ledger audit
canon generate --sources examples/records --output /tmp/policy-report.md
```

### Quick start & offline verification

```bash
cargo fmt --check
cargo test --release --locked
cargo build --release --locked

# Offline demo playback from examples/results/
./scripts/demo.sh

# Live Savant round-trip (requires SUBQ_API_KEY or ~/.config/subq/key)
RUN_MODEL=1 ./scripts/demo.sh

# Inspect and compile bundled examples offline
cargo run -- --project examples/book context
cargo run -- --project examples/book compile --output /tmp/canon-book.md
cargo run -- --project examples/million-context context
cargo run -- --project examples/million-context compile --output /tmp/canon-multivolume.md
```

Canon is independent and self-contained. MIT licensed ([LICENSE](LICENSE)).

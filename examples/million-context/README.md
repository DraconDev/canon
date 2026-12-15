# Multi-Volume 2.5M-Token Series Example (*The Archive of Returning Names*)

This project is Canon’s full-scale, multi-volume long-context demonstration. Its `documents/` directory contains **14 complete public-domain books** totaling **1,594,675 words** (`9,031,445` characters). Including `canon.toml`, `bible/`, and all 14 manuscript chapters, the project comprises **31 source files · 9,156,684 characters · ~2,289,171 source tokens (estimate)**.

## Multi-Volume Arc (2 Volumes · 14 Chapters · 21,273 Words)

Configured via `[[volumes]]` in `canon.toml`:

- **Volume I: The Archive of Returning Names** (`manuscript/0001.md`–`0010.md`) — 10 chapters, **15,286 words** (`81,892` characters). Grounded primarily in *A Tale of Two Cities*, *Great Expectations*, *Moby-Dick*, and *Sherlock Holmes*.
- **Volume II: The Unrestored Enclosures** (`manuscript/0011.md`–`0014.md`) — 4 chapters, **5,987 words** (`33,377` characters), anchored by `bible/volume-2.md`. Resolves Volume I’s remaining torn-page register entries (`J. C. Messenger` and `M. D. Banker`, honoring Pouncey’s testimony in `0009.md:63` that both men are dead) and recovers Enclosure No. 3 (`0004.md:49`, `0010.md:19`) while drawing literal evidence from previously untapped books in `documents/` (*Crime and Punishment*, *Jane Eyre*, *Frankenstein*, and *Adventures of Huckleberry Finn*) alongside Volume I’s core texts.

## Live `subq-savant-1.4` Verification (`run.log` & `reports/`)

Every chapter, continuity check, full-series audit, and cross-volume report was generated and verified live against `subq-savant-1.4`, with raw usage recorded in `run.log` (**118 recorded API calls** from **2,502,502** up to **2,549,491 peak input tokens**):

- **Per-chapter continuity reports (`reports/0001-1.md`–`0014-2.md`):** All Volume II chapters (`0011-1.md`, `0012-1.md`, `0013-2.md`, `0014-2.md`) and accepted Volume I reports (`0001-1.md`–`0003-1.md`, `0005-1.md`, `0008-1.md`, `0009-4.md`, `0010-1.md`) end with `0 possible conflicts` and locally line-checked quotations (while Volume I's `0004-1.md`, `0006-1.md`, and `0007-1.md` used `Model review fallback enabled` before `audit-1.md` verified all 10 Volume I chapters with `0 possible conflicts`). Earlier rejected drafts (`0009-1.md`–`0009-3.md`, `0013-1.md`) remain in `reports/` as observed evidence of Canon’s conflict-detection loop.
- **Full-series multi-volume audits (`reports/audit-1.md`, `audit-2.md`, `audit-3.md`):** `audit-1.md` verified Volume I (2,523,996 input tokens, 0 conflicts). `audit-2.md` (2,535,780 input tokens) flagged a subtle inner-vs-outer seal contradiction in the initial `0014.md` draft; after regenerating `0014.md` (`0014-2.md`), `audit-3.md` audited **all 14 chapters across both volumes against `bible/` and all 14 novels** in a single **2,535,598 input · 15,799 output token** call with **0 possible conflicts**.
- **Cross-volume synthesis (`reports/cross-volume-report.md` & `cross-volume-report.review.md`):** Generated via `canon generate --sources` (**2,538,792 input · 8,267 output tokens**) and verified (**2,540,813 input · 6,654 output tokens**, **0 possible conflicts**), bringing `reports/` to **24 report files**.

## Commands

Run the multi-volume browser studio:

```bash
canon -p examples/million-context
```

Inspect the source count and file list:

```bash
canon -p examples/million-context context
```

Compile both volumes into a single Markdown manuscript with volume headings:

```bash
canon -p examples/million-context compile --output /tmp/archive-of-returning-names.md
```

Run a full multi-volume continuity audit or cross-volume report:

```bash
canon -p examples/million-context audit
canon generate --sources examples/million-context --output /tmp/cross-volume-report.md --task "Trace every cross-volume callback, register entry, and primary-source verification connecting Volume I and Volume II."
```

The corpus consists of complete Project Gutenberg texts. It is intentionally a large primary-text library so the example demonstrates the full-context multi-volume book workflow rather than a summary or RAG workflow.

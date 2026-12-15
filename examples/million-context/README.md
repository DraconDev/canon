# Multi-Volume 2.5M-Token Series Example (*The Archive of Returning Names*)

This project is Canon’s full-scale, multi-volume long-context demonstration. Its `documents/` directory contains **14 complete public-domain books** totaling **1,594,675 words** (`9,031,445` characters). Including `canon.toml`, `bible/`, and all 20 manuscript chapters, the project comprises **38 source files · 9,214,114 characters · ~2,303,529 source tokens (estimate)**.

## Multi-Volume Arc (3 Volumes · 20 Chapters · 30,305 Words)

Configured via `[[volumes]]` in `canon.toml`:

- **Volume I: The Archive of Returning Names** (`manuscript/0001.md`–`0010.md`) — 10 chapters, **15,291 words**. Grounded primarily in *A Tale of Two Cities*, *Great Expectations*, *Moby-Dick*, and *Sherlock Holmes*.
- **Volume II: The Unrestored Enclosures** (`manuscript/0011.md`–`0014.md`) — 4 chapters, **5,987 words**, anchored by `bible/volume-2.md`. Resolves Volume I’s remaining torn-page register entries (`J. C. Messenger` and `M. D. Banker`, honoring Pouncey’s testimony in `0009.md:63` that both men are dead) and recovers Enclosure No. 3 (`0004.md:49`, `0010.md:19`) while drawing literal evidence from *Crime and Punishment*, *Jane Eyre*, *Frankenstein*, and *Adventures of Huckleberry Finn*.
- **Volume III: The Remaining Witnesses** (`manuscript/0015.md`–`0020.md`) — 6 chapters, **9,027 words**, anchored by `bible/volume-3.md`. Uncovers the cellar chest, the 1890 Funchal cabinet photograph, the Falmouth *Gazelle* quay-book, and the pressed Madeira white flowers through the Old Bailey trial and 414-volume catalogue finale while drawing on *War of the Worlds*, *Alice’s Adventures in Wonderland*, *Tom Sawyer*, *Metamorphosis*, *Pride and Prejudice*, and *The Time Machine*.

## Live `subq-savant-1.4` Verification (`run.log` & `reports/`)

Every chapter, continuity check, full-series audit, and cross-volume report was generated and verified live against `subq-savant-1.4`, with raw usage recorded in `run.log` (**168 recorded API calls** from **2,502,502** up to **2,550,982 peak input tokens**):

- **Per-chapter continuity reports (`reports/0001-1.md`–`0020-1.md`):** All Volume II and III accepted chapters (`0011-1.md`–`0020-1.md`) and Volume I accepted chapters (`0001-1.md`–`0003-1.md`, `0005-1.md`, `0008-1.md`, `0009-4.md`, `0010-1.md`) end with `0 possible conflicts` and locally line-checked quotations. Earlier rejected drafts (`0009-1.md`–`0009-3.md`, `0013-1.md`, `0017-1.md`, `0018-1.md`) remain in `reports/` as observed evidence of Canon’s conflict-detection loop.
- **Full-series multi-volume audits (`reports/audit-1.md`–`audit-8.md`):** `audit-1.md` verified Volume I (`0` conflicts). `audit-3.md` verified Volumes I–II (`2,535,598` input tokens, `0` conflicts). Across Volume III, `audit-4.md`–`audit-7.md` flagged subtle cross-volume inventory and recognizance discrepancies (406 vs. 414 volumes, Pouncey's bail, duplicate cellar copies), and after reconciling them, **`audit-8.md` audited all 20 chapters across all 3 volumes against `bible/` and all 14 novels** in one **2,550,850 input · 5,051 output token** call with **0 possible conflicts**.
- **Cross-volume synthesis (`reports/cross-volume-report.md` & `cross-volume-report.review.md`):** Generated via `canon generate --sources` (**2,538,792 input · 8,267 output tokens**) and verified (**2,540,813 input · 6,654 output tokens**, **0 possible conflicts**), bringing `reports/` to **37 report files**.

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

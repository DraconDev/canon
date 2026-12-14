# Tide Ledger long-context example

This is a full-context Canon demonstration built around the complete public-domain text of Robert Louis Stevenson’s *Treasure Island*. The source is stored in `documents/treasure-island.txt` and is about 68,000 words.

Canon generated three connected chapters for a new serial, *The Tide Ledger*. Each chapter was requested with the complete novel, project configuration, and the chapters already written in this project. The generation logs report roughly 100,000 input tokens for each drafting or review pass.

Generated output is in `manuscript/0001.md` through `manuscript/0003.md`. Review certificates are beside them in `reports/`.

Open it in the browser with

```bash
canon -p examples/tide-ledger
```

Compile the generated sequence with

```bash
canon -p examples/tide-ledger compile --output /tmp/tide-ledger.md
```

The source text came from [Project Gutenberg’s Treasure Island](https://www.gutenberg.org/ebooks/120).

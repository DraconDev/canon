# Two-million-token serious-book example

This project is the larger Canon demonstration. Its documents directory contains 14 complete public-domain books totaling 1,594,675 words and approximately 2,257,994 source tokens by Canon’s offline estimate.

Canon generated the opening chapter of *The Archive of Returning Names* from that complete library. The actual SubQ request recorded **2,502,502 input tokens** for the draft, followed by additional full-context continuity passes. The generated chapter is in `manuscript/0001.md` and its verified continuity report is in `reports/0001-1.md`.

Run the browser view with

```bash
canon -p examples/million-context
```

Inspect the source count with

```bash
canon -p examples/million-context context
```

The corpus consists of complete Project Gutenberg texts. It is intentionally a large primary-text library so the example demonstrates the long-context book workflow rather than a summary workflow.

# Two-million-token serious-book example

This project is the larger Canon demonstration. Its documents directory contains 14 complete public-domain books totaling 1,594,675 words and approximately 2,257,994 source tokens by Canon’s offline estimate.

Canon generated the complete ten-chapter arc of *The Archive of Returning Names* (15,286 words) from that complete library. Each drafting and review request used roughly 2.5 million input tokens. The generated chapters are in `manuscript/0001.md` through `manuscript/0010.md`, with continuity reports and full-manuscript audit results in `reports/`.

Run the browser view with

```bash
canon -p examples/million-context
```

Inspect the source count with

```bash
canon -p examples/million-context context
```

The corpus consists of complete Project Gutenberg texts. It is intentionally a large primary-text library so the example demonstrates the long-context book workflow rather than a summary workflow.

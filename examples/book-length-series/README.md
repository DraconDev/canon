# Canon long-series example

This project starts with 27 manuscript chapters, a cast bible, canon configuration, and a notice document. Canon generated chapters 0028 through 0030 from that full source set with the task below.

```text
Continue the series for three connected chapters. Use the full manuscript, cast bible, canon and notice as the source of truth. Resolve the open crossing mystery, preserve established names and chronology, and create a clear payoff that depends on an early detail.
```

The generated chapters are in `manuscript/0028.md` through `manuscript/0030.md`. The continuity reports are in `reports/0028-1.md` through `reports/0030-1.md`.

The same example also includes `reports/source-report.md`, generated from the three files in `examples/records` with a source-grounded comparison task. It demonstrates the document workflow alongside the book workflow.

`reports/audit-2.md` is a full-manuscript continuity audit completed with Savant’s semantic review response. Canon accepts both the original review schema and the alternate conflict format returned by Savant, then verifies every quoted passage locally.

`reports/source-report-3.md` and `reports/source-report-3.review.md` are a fresh document run using the same semantic review path. The review cites the amendment and committee minutes directly with quotations verified against the local files.

Run the context check and compile the result with

```bash
canon -p examples/long-series context
canon -p examples/long-series compile --output /tmp/long-series.md
```

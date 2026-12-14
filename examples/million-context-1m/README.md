# Million-token Canon example

This project demonstrates Canon sending a genuinely large source library to SubQ. It contains eight complete public-domain books in `documents/`, totaling 822,637 words and approximately 1,158,346 source tokens by Canon’s offline estimate.

Canon generated `manuscript/0001.md` as the opening of *The Index of Returning Names*. The generation log recorded 1,280,359 input tokens for the first draft and more than 1.28 million input tokens for the continuity passes. The chapter was produced from the complete source files, with no summaries or embeddings replacing them.

Open the project in the browser with

```bash
canon -p examples/million-context-1m
```

Inspect the source count with

```bash
canon -p examples/million-context-1m context
```

The books are public-domain Project Gutenberg texts. The source set includes *Alice’s Adventures in Wonderland*, *Frankenstein*, *Adventures of Huckleberry Finn*, *Jane Eyre*, *Pride and Prejudice*, *The Adventures of Sherlock Holmes*, *A Tale of Two Cities*, and *The Time Machine*.

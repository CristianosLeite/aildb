# TODO

The work that is left, step by step, in the order it is taken. An item
is a checkbox under the section of its step. One item is one commit,
with its tests and its documents. When it is completed it is moved to
`BACKLOG.md`, under the same section; a step of which nothing is left
has no section here. The decisions behind the steps are in
`.agents/knowledge/architecture/`, and the questions still to be
decided in `.agents/knowledge/status/open-items.md`.

## 5. Embeddings in the process

- [ ] Metal on a card of Apple that is no virtual one: the feature
  was built and its test passed on a runner of GitHub, whose virtual
  card took three times what its processor took
  (`docs/embedding.md`).
- [ ] An image as the data of a record, embedded by a model whose
  texts and images share one space. The experiment it began with
  was made on 2026-12-09: llama.cpp gives such an embedding, by the
  feature `mtmd` of its crate and a model of two files, and each of
  four pictures was nearest to the text that says what it shows
  (`.agents/knowledge/architecture/embedding.md`). What is left is
  the engine itself: a model that is a GGUF file and its projector,
  `Embedder` given an image, and `aildb embed` of one.
- [ ] The context of a model sized for the card it is made on. A
  context and its batch are the context the model was trained
  with, at most 8192 tokens (`src/embed/llama.rs`). On 2026-12-14,
  at `3e0fa2f` built with `cuda` and CUDA 13.3, Qwen3-Embedding-0.6B
  Q8_0 (SHA-256 `06507c7b…3e439`), whose context is 32768, was
  refused by an NVIDIA GeForce RTX 3050 Laptop GPU of 4 GB with any
  number of its layers there; `--gpu-layers 0` embedded. A copy of
  the sources with 2048 in the place of 8192 embedded on the card,
  with at most 2156 MiB of its memory in use. What is left: a
  context no larger than the texts of a run need or than the card
  holds, and a test of it.
- [ ] The cause of a context that llama.cpp does not make. The line
  of that run was "llama.cpp could not make a context: null
  reference from llama.cpp", with nothing of the memory of the
  card.
- [ ] The prefixes of Qwen3-Embedding in `docs/embedding.md`: none
  before a document, and before a query the line "Instruct: Given a
  web search query, retrieve relevant passages that answer the
  query", a line end and "Query:".

## 6. The index of a directory

- [ ] An image file as one record; it waits for the image embedding
  of step 5.

- [ ] Report partially indexed PDFs by path and original page
  number. Preserve usable chunks and expose the information in
  structured output for CLI, desktop and MCP consumers.

## 8. The desktop interface

The window is the program `aildb-desktop`, in a repository of its
own since 2026-12-06; what is left of it is in its `docs/TODO.md`.

## 9. Measurements and evaluation

- [ ] The latency target waits for review: a warm search of
  1,000,000 records of 768 dimensions at the 99th percentile within
  50 ms with 0.95 of the ten best records. The exact search with
  the integers of 8 bits met it on the machine of
  `docs/performance.md`, and on 2026-12-10 with a million passages
  of text that the engine embedded, 34.13 ms
  (`docs/evaluation.md`).

- [ ] Add labeled Portuguese technical queries with direct wording,
  paraphrases and unanswerable examples. Compare Nomic variants
  with multilingual GGUF alternatives using identical corpus and
  chunking, model-specific prefixes, MRR and recall@k.
- [ ] Document score interpretation. Evaluate an opt-in score
  threshold and lexical or hybrid retrieval for identifiers and
  abbreviations. Calibrate abstention by model and corpus against
  labeled examples and preserve the default top-k behavior.
- [ ] Publish a search-to-answer smoke example with an external
  generator. Pass source path and line or page ranges. Verify a
  cited answer for a known question and explicit abstention when
  evidence is missing. Measure retrieval and generation separately.
- [ ] Run a release smoke test with a real GGUF on a physical GPU.
  Record the selected backend, model identity and build revision.
- [ ] The comparison of 2026-12-14 made with the tools of the
  repository and written in `docs/evaluation.md`. It compared
  nomic-embed-text v1.5 Q4_K_M (SHA-256 `d4e38889…95ac`) with
  Qwen3-Embedding-0.6B Q8_0 at `3e0fa2f`, on an Intel Core
  i7-12700H and an NVIDIA GeForce RTX 3050 Laptop GPU of 4 GB. It
  was run by scripts that are kept outside the repository, so its
  figures are no figures of a document yet:
  - `examples/eval` on the corpora `aildb` and `hiredis`, cloned as
    `tools/eval.sh` clones them, with `--int8 on`. In the first 1,
    5 and 10 and the mean reciprocal rank, on the processor: nomic
    6, 7, 7 and 0.6618 for `aildb`, 1, 5, 5 and 0.2725 for
    `hiredis`; Qwen3 7, 8, 8 and 0.7401, and 3, 7, 9 and 0.4391. On
    the card: nomic 6, 7, 7 and 0.6606, and 2, 5, 5 and 0.3390;
    Qwen3, in the copy with a context of 2048, 7, 8, 8 and 0.7403,
    and 3, 7, 9 and 0.4461.
  - `aildb index` of the 531 records of `aildb` and the 739 of
    `hiredis`: on the processor 84 and 111 seconds with nomic, 754
    and 715 with Qwen3; on the card 10.7 and 13.4 seconds with
    nomic and at most 290 MiB of its memory, 47.5 and 47.2 with
    Qwen3 and at most 2156 MiB.
  - 24 texts of three lines in Portuguese, written for the run, and
    for each a question in its words and one in other words. Each
    model had every text first for the question in its words. For
    the one in other words nomic had 4 of 24 first and 9 in the
    first 3, Qwen3 17 and 23; without its line of instruction Qwen3
    had 17 and 22.
  - `aildb search --text` of those questions, a process each, the
    median: 77 ms with nomic and 809 ms with Qwen3 on the processor,
    337 and 560 ms on the card. At most 155 MB and 1.6 GB of memory
    on the processor.
  - Of 8 questions that no text answers, the highest first score
    was 0.768 with nomic and 0.650 with Qwen3, above the first
    score of 11 of 28 and 18 of 41 right answers: a threshold on
    the score does not tell them apart.
  What it did not measure: the corpus `ail`, a search with the
  model kept loaded, and Qwen3 as a file of 4 bits.

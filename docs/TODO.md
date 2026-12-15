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

## 6. The index of a directory

- [ ] An image file as one record; it waits for the image embedding
  of step 5.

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

- [ ] A search by the words themselves, beside the vectors or in
  their place, for a query that is a code or an abbreviation: of the
  eight queries of `example/eval-pt` that are a code of a text, both
  models that were compared find five or six at the first place
  (`docs/evaluation.md`). To be tried against those labels, with the
  result of a search without it kept as it is.
- [ ] The corpus `ail` with Qwen3-Embedding, and a file of Qwen3 of
  4 bits, which the comparison of 2026-12-15 did not measure.
- [ ] Publish a search-to-answer smoke example with an external
  generator. Pass source path and line or page ranges. Verify a
  cited answer for a known question and explicit abstention when
  evidence is missing. Measure retrieval and generation separately.

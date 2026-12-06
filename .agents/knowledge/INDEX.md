# Knowledge index

The pages here are about aildb in Rust. The decisions of aildb in AIL, which this engine follows, are in the knowledge base of that repository (https://github.com/CristianosLeite/aildb, `.agents/knowledge/`).

## architecture
- [Starting point](architecture/starting-point.md) — why a new engine in Rust; one executable, embeddings in the process, no provider that is a command, a new file that is appended to; where each open item of aildb in AIL went; what waits for review
- [The file format](architecture/format.md) — a header and blocks, a head that is checked and parts that only `check` sums, records as a name and typed fields with the keys of a segment, sections for what a command keeps, no schema of the whole file; chosen by the agent, to be reviewed
- [The search](architecture/search.md) — scores of binary32 in 16 partial sums so that they are the same bits everywhere and the loop is vectorized; ties by place; integers of 8 bits as bounds, not as an approximation; filters on rows

## testing

## status
- [Open items](status/open-items.md) — the decisions still to be taken or reviewed

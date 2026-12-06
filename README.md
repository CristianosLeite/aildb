# aildb

aildb is a local, file-based vector database: it turns data into
embeddings, stores them in one portable file and gives the nearest
records back for a query. It is one executable for Linux, Windows and
macOS, with a command line, a server of the Model Context Protocol and a
desktop interface, and it computes the embeddings itself from a model
file on the disk. Nothing else is installed and no server is run.

This repository is the engine written in Rust. It follows
[aildb in AIL](https://github.com/CristianosLeite/aildb), whose files it
does not read: the file format and the interface were designed again.

It is being written. [docs/TODO.md](docs/TODO.md) has the steps and what
each is to have; [AGENTS.md](AGENTS.md) says how the repository is
worked on.

aildb is distributed under the Apache License 2.0 ([LICENSE](LICENSE)).

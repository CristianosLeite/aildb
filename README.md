# aildb

aildb is a local, file-based vector database: it turns data into
embeddings, stores them in one portable file and gives the nearest
records back for a query. It is one executable for Linux, Windows and
macOS, with a command line and a server of the Model Context Protocol,
and a library for a program in Rust, and it computes the embeddings
itself from a model file on the disk. Nothing else is installed and
no server is run. Its desktop client is a program of its own,
[aildb-desktop](https://github.com/CristianosLeite/aildb-desktop).

Since its version 0.3.0 aildb is written in Rust. The versions before
it were written in AIL, and their sources are in the history of this
repository, at the tag `v0.2.3`; their files are not read: the file
format and the interface were designed again.

[docs/usage.md](docs/usage.md) has the commands and
[docs/install.md](docs/install.md) the way from an archive to a
directory that is searched. [docs/TODO.md](docs/TODO.md) has what is
left to do, and [AGENTS.md](AGENTS.md) says how the repository is
worked on.

aildb is distributed under the Apache License 2.0 ([LICENSE](LICENSE)).

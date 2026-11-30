---
title: A provider that holds the model loaded
last-verified: 2026-11-29
sources: [conversation 2026-11-29, docs/TODO.md step 18, docs/provider.md, adapters/ollama.aiw, a llama-server of llama.cpp (e365e65, the one Docker Desktop has) asked on 2026-11-29]
status: current
---
# A provider that holds the model loaded

**Summary.** A provider is a process a request, so a search by text loads the model
before it embeds one text, and on a graphics card that load is most of the search. The
user asked for a provider that serves searches (2026-11-26) and decided what it is on
2026-11-29: an adapter that asks `llama-server` of llama.cpp over HTTP, a server the
user starts and ends, and a search that finds no server fails and says how one is
started. It is `aildb-llama-server`, `adapters/llamaserver.aiw`.

## Decisions

- **`llama-server` over HTTP, behind an adapter** (user, 2026-11-29). The adapter speaks
  the protocol of `docs/provider.md` unchanged, so `aildb` has no word of it, and it asks
  `/v1/embeddings` of the server as `aildb-ollama` asks Ollama. It needs no new service of
  AIL and is compiled for Windows. Rejected: a process of aildb's own that holds
  `llama-embedding` and answers on a socket of the Unix domain, which the runtime of AIL
  has not, so that it would be of Linux alone or wait for a version of AIL.
- **The user starts and ends the server** (user, 2026-11-29), as with Ollama. aildb has
  no daemon and starts none; who wants nothing running keeps `aildb-llama`. Rejected:
  the first search starting a server that stays, which leaves a process nobody asked
  for by name and needs somebody to end it; and `aildb-mcp -d` holding one for its
  session, which serves no search from a command line.
- **A search with no server fails and says how one is started** (user, 2026-11-29): the
  adapter ends with the status 1 and a line with the command, and `aildb` with 7.
  Rejected: to fall back to a process a request, for which a configuration would have
  to name the program and the model file too, and the vectors of the two ways would
  have to be the same.
- **The route is `/v1/embeddings`** (agent). A llama-server (e365e65) started with
  `--embedding` answered it on 2026-11-29 with an object for each text in `data`,
  `embedding` and `index`, the vectors of the norm 1; a request of no texts is the
  status 500 there, so the adapter answers that one itself, with no vectors.
- **The allowed command is the adapter with its endpoint** (agent, for the user to
  review), as for `aildb-ollama`: the rule of which commands are run is of the program
  that `aildb` starts, and the server is a process the user started on their own
  machine, which the adapter reaches at the address the user gave. The endpoint is an
  argument of the command and so of the identity of the configuration: another port is
  another identity, as another address of Ollama is.
- **Which model the server holds is declared, not verified** (agent, for the user to
  review). The request names the model of the index and the server answers with the
  one it was started with; nothing compares them, as nothing compares what Ollama has
  under a name. A server with another model of the same dimension gives vectors that
  the index takes. Rejected for now: asking `/v1/models` or `/props` of the server,
  whose answer names a path or an alias that the user chose, not the weights.
- **An index is made and searched through the same provider** (agent). The arguments of
  a command are of its identity, so a directory that was indexed with `aildb-llama` is
  embedded again when its provider becomes `aildb-llama-server`. That is right where
  the vectors differ and waste where they do not; a way to say that two commands are
  one provider is an older open item (`review-5eeba0b.md`).
- **The default endpoint is `http://127.0.0.1:8080`**, where llama-server listens if it
  is told nothing, and no variable of the environment names another: `-e` does.

## Unchecked

- A text longer than the model reads: Ollama is told to cut it, and llama-server is
  asked as it is and may refuse; the adapter passes on what it says.
- A server on another machine, and one behind a key (`--api-key`): the adapter sends
  none.

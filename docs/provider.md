# The embedding provider

An index of a directory is made of vectors that an embedding model gives
for texts, and a search by text needs the vector of the query from the
same model. aildb computes no embedding. It asks an **embedding
provider** for them: a program outside aildb, which the user chooses
apart from the LLM that asks the questions. This page says what a
provider is asked and what it is to answer, how an index remembers which
provider made it, and what aildb checks of an answer.

`src/lib/config.aiw` is the configuration and `src/lib/provider.aiw` the
requests, the running of the command and the reading of an answer;
[library.md](library.md) lists their functions. Three providers come
with aildb, `aildb-llama` for a model file run by llama.cpp, a process
a request, `aildb-llama-server` for the same model held loaded by a
`llama-server` that you start, and `aildb-ollama` for a model that
Ollama serves; any program that reads a request and prints an answer
is a fourth.

## Two operations

A provider is asked for one of two things:

- **documents**: the vectors of some texts that are to be found, the
  chunks of the files of an index, several in one request;
- **query**: the vector of one text that asks, the query of a search.

They are apart because models are trained to be told which of the two a
text is. nomic-embed-text wants `search_document: ` before the one and
`search_query: ` before the other; another model takes an instruction
for queries alone, or a parameter. What is done with the operation is
the provider's, from the settings of the configuration it is sent.

## The configuration of an index

The provider of an index is configured once, when the index is made, in
the file `.aildb/config` of the indexed directory. It is text, one line
for each thing, a word, a tab and a value. The time and the number of
texts of a request may be edited by hand; the command and what the
identity of the configuration is made of are used only as you gave them
with the options ([below](#which-commands-are-run)):

```
aildb	1
provider	ollama
model	nomic-embed-text
revision	0a109f422b47
dimension	768
timeout	120000
batch	32
set	document_prefix	search_document: 
set	query_prefix	search_query: 
arg	/usr/local/bin/aildb-ollama
```

| Line | Is |
|---|---|
| `aildb 1` | the first line: the version of this file |
| `provider` | a name for the provider, 1 to 255 bytes; it says whose vectors these are, not how the program is started |
| `model` | the model, 1 to 255 bytes; it is the model identifier of the snapshot ([format.md](format.md)) |
| `revision` | which weights of the model, up to 255 bytes: a digest, a tag, the name of a file. The line may be left out |
| `dimension` | the elements of a vector, 1 to 65536 |
| `timeout` | the milliseconds one request may take, 1 to 3600000; 120000 if the line is left out |
| `batch` | the most texts of one request for documents, 1 to 1024; 32 if the line is left out |
| `groups` | the most records of a group of the snapshot, 0 to 4294967295 (`aildb index -g`); the line is left out for a snapshot without groups. It is of the snapshot and not of the provider, and no part of the identity |
| `fingerprint` | 64 digits for the bytes of the program of the command and of the files it depends on, as they were when `aildb index` was given the options; written for a provider that was given no name with `-n`, and left out for one that was |
| `set` | a setting: a name, a tab and a value. The name is 1 to 255 bytes and is there once; the value is up to 4095 bytes and may be empty. Any number of lines |
| `arg` | an argument of the command that is the provider, up to 4095 bytes; the first is the program, a path from the root. At least one line, in their order |
| `file` | a file the command depends on, a path from the root of up to 4095 bytes, as `-f` and `-x` of `aildb index` found it; on Windows a path from the root starts with a drive, as `C:\models\m.gguf`, or names a share, and a configuration that was written on the other system is refused for such a line. Up to 64 lines, or none |

Every value is a string as a snapshot holds one: well-formed UTF-8
without control bytes. The file ends with a line feed. A file that was
edited on Windows may have a carriage return before each line feed,
which is read as the end of the line on every system; `aildb` writes
none. Lines of the
first eight words are there once at most, in any order after the first;
the settings are written in the order of the bytes of their names,
whatever order they were given in. A file that is not this is refused
with the number of the line at fault.

## The identity of a configuration

Two vectors can be compared only if the same model made them in the same
way. The dimension does not say that: two models may share it, and one
model with another prefix gives other vectors. So a configuration has an
**identity**, 32 bytes, and vectors of two identities are never put
together: the identity names the file of kept vectors and stands in the
manifest of an index, and a configuration with another identity starts
from no vector.

The identity is the SHA-256 of this text, where `<s>` stands for the
number of bytes of a string in decimal, a colon and the bytes, and a
number is in decimal:

```
aildb-provider 3
<provider>
<model>
<revision>
<fingerprint>          empty for a provider with a name of its own
dimension
number of settings
<name><value>          one line for each setting, in the order of the names
number of arguments of the command after its program
<argument>             one line for each of them, in their order
```

each line ended by a line feed. What changes the vectors is in it: the
provider, the model, its revision, the dimension and every setting. So
are the arguments of the command after its program, because a provider
is told there what aildb cannot know to matter: `aildb-llama` takes its
model file with `-m` and gives what follows `--` to llama.cpp. An
argument that changes, a path of a model file that moved among them,
is therefore another identity, and every text is asked for again; that
costs time once, where the same vectors under two arguments that differ
would be an index of two models. What is not in it: the time and the
number of texts of a request.

**The program of the command** is in it twice, for a provider that is
given no name. Without `-n`, the name is the path of the program from
the root, as `aildb index` found it: another program at another path is
another provider, even one of the same last name, and starts from no
vector. And the line `fingerprint` is of its bytes and of the bytes of
the files named with `-f` and `-x`, as they were when the options were
given: the SHA-256 of `aildb-fingerprint 1` and, on a line each, the
digits of the SHA-256 of the program and of each of those files in
their order. So a program that was changed at its path, or a script of
it that was, is another provider the next time the options are given,
and every text is asked for again. That is the moment at which a
changed file of the indexed directory is allowed again
([below](#which-commands-are-run)), so what such a file made before it
changed is never given out as made by what it is now.

With `-n NAME` you say what the provider is, and aildb takes your word:
there is no fingerprint, and the same name, model, settings and
arguments are the same identity under whatever path and with whatever
bytes. So a provider that you move or update keeps its vectors if it
has a name, and one that you replace by another under the same name
mixes the vectors of the two, which is yours to avoid: give the other
another name. A name is 1 to 255 bytes, so a program whose path is
longer needs one.

aildb cannot see the weights a provider runs. The identity is what the
configuration **says**: a model file that was replaced under the same
path and is not named with `-f`, or a model that a service replaced
under the same name, has the same identity, and its vectors are mixed
with the old ones. The revision is the line to change then. And the
fingerprint is taken when the options are given, not for every search:
a program outside the indexed directory that an update of the system
replaced at its path stays allowed, and keeps its identity until the
options are given again.

## Which commands are run

The configuration lies in the indexed directory, and a directory may be
somebody else's: a checkout of a repository can have a `.aildb/config`
in it, whatever its `.gitignore` says. Its command would run with your
rights the first time the directory is searched by text, by you or by a
coding agent through `aildb-mcp`. So the file alone starts nothing.

A command is run only if **you named it for that directory** on this
machine: `aildb index DIRECTORY -i MODEL -d DIMENSION -- COMMAND` notes
the command, every argument of it, the file its program is and the
files you say it depends on, as allowed for the directory, in a file of
yours outside every indexed directory:

```
$XDG_CONFIG_HOME/aildb/trusted      if the variable is a path from the root
$HOME/.config/aildb/trusted         else
```

**That file is never one of the directory it speaks for.** A line of it
is a sum of things the directory knows, so whoever can write the file
can allow any command. Before the file is read or made, aildb looks
where its path leads, the file and the directory it is in, with their
symbolic links followed and by the names the kernel has, as far as the
path is there. If that is the indexed directory or a place in it, as
when the directory of your configuration is indexed, or your home
directory with the file in `.config` below it, or when a link leads
there, the command ends with status 2, and nothing is read, written or
run:

```
aildb: t: the file of the commands you allowed, /home/me/t/cfg/aildb/trusted, lies in this directory or leads into it, so the directory could allow its own provider: nothing of it was read, written or run. Set XDG_CONFIG_HOME to a directory outside the one that is indexed
```

A link on the way that leads to nothing is not followed to be made:
nothing is allowed then, as without `HOME`.

**The program is found once, when you name it.** A name without a slash
is looked for in the directories of `PATH` as they are then, and a path
that does not start at the root is taken from the directory the command
is in; the configuration gets the result, a path from the root, as the
first argument of the command. A search started later in another
directory, or with another `PATH` in which the same name is another
program, as an MCP server may be, runs the program you named. The links
of the path are not resolved in the configuration, so a program that
looks at the name it was started by sees the one you gave. A program
that is no file that can be run ends `aildb index` with status 2.

**What else the command runs or reads, you name.** aildb does not guess
which arguments are files. `-f FILE` names a file that the command
depends on, a script given to an interpreter or a model file, and `-x
PROGRAM` a program that the command runs; both are found once, like the
program of the command (`-f` from the directory the command is in, `-x`
in `PATH` if it has no slash), and the configuration gets a line `file`
with the path from the root. An argument of the command that is the same
bytes as what `-f` or `-x` was given becomes that path, so the command
is run with it whatever directory and `PATH` a search has:

```
aildb index . -i m -d 384 -f embed.py -- python3 embed.py
aildb index . -i m -d 768 -x llama-embedding -- aildb-llama -m ~/m.gguf -x llama-embedding
```

write `arg /usr/bin/python3`, `arg /home/me/project/embed.py` and `file
/home/me/project/embed.py`, and for the second `arg
/opt/llama.cpp/bin/llama-embedding` after `arg -x` with a line `file` of
the same path. Each such file is allowed as the program is: by the file
its path leads to, and by its bytes if it lies in the indexed directory.

A line of the file is the SHA-256, in 64 digits, of this text, with
`<s>` and the numbers as in the identity above, and after a tab the
directory, for whoever reads the file:

```
aildb-trust 4
DIGITS                 the identity of the configuration, above
<directory>
number of arguments
<argument>             one line for each, the program first
<file>                 the file the program is
file DIGITS            or a line "-"
number of files        the lines "file" of the configuration
<path>                 for each of them: its path as the line has it,
<file>                 the file that path is,
file DIGITS            or a line "-"
```

The directory is the path the kernel gives for it, from the root and
with no symbolic link in it (`/proc/self/fd`), so it is the same under
whatever name it was given. `<file>` is what the kernel gives the same
way for the program, or for a file the command depends on: the file
that would be run or read now. The line after it is `file` and the
SHA-256 of the bytes of that file if it lies below the directory, and
`-` if it does not. The identity is the first line, so a line allows
one configuration and not only one command: a program of the directory
whose bytes changed is allowed again by the options, and the line that
is noted then has the fingerprint of the new bytes in its identity. It
does not allow the configuration that is still in `.aildb/config`
while the run goes on, or after it was killed, whose vectors are of the
old bytes. Before a configuration that was read
from the file is used, by `aildb index` without options and by `aildb
search --text`, the line is looked for. If it is not there, nothing of
the configuration is run and the command ends with status 2 and one line
that names the command of the file and says how to allow it, which is
to give the options yourself:

```
aildb: c: the configuration of this index names a provider that was not set up by you on this machine, or whose program or a file it depends on is no longer the file it was, and nothing of it was run. Its command is: /bin/sh -c 'touch ran'; to allow it, name the provider yourself: aildb index c -i m1 -d 8 ... -- COMMAND
```

- **What takes the permission away**: an argument of the command changed
  in the file by hand, the program among them, or a program that is no
  path from the root; a line `file` changed, added or taken out; the
  directory moved or copied; another machine or another user; a link on
  the way to the program, or to a file the command depends on, that
  leads to another file than it did, which an update of a system that
  names its programs by links can be too; such a file that is gone; and,
  for a program or a file that lies in the indexed directory, any change
  of its bytes, as a checkout of another branch makes. A file of the
  directory that is named is read whole for every search, so a model
  file of gigabytes is better kept outside it. And any line of the
  configuration that is a part of its identity: the name, the model,
  its revision, the fingerprint, the dimension or a setting changed by
  hand. The time and the number of texts of a request may be edited.
- **What it does not see**: the bytes of a program or a file outside
  the directory, which are yours or your system's, and a file that the
  command reads and you did not name: `-- python3 embed.py` without `-f
  embed.py` allows `python3` and the word `embed.py`, which is then read
  from the directory the search is started in, whatever it is there.
  What a named file reads in turn, a module that a script imports, is
  named too or is not seen. Between the look at a file and its use it
  can be replaced by whoever can write there.
- **Without `HOME` and `XDG_CONFIG_HOME`**, or where the kernel has no
  `/proc`, nothing is allowed and nothing can be: `aildb index` with
  options ends with status 4 before the provider is asked.
- **To take a permission back**, remove its line from the file, or the
  file.
- A program that searches a snapshot, `aildb search INDEX -q`, and the
  library run no command and look at none of this.

## The protocol, version 1

A request is one object of JSON on one line:

```
{"aildb":1,"op":"documents","model":"nomic-embed-text","revision":"0a109f422b47","dimension":768,"settings":{"document_prefix":"search_document: ","query_prefix":"search_query: "},"files":["/opt/llama.cpp/bin/llama-embedding"],"texts":["first text","second text"]}
```

| Member | Is |
|---|---|
| `aildb` | the version of the protocol, 1 |
| `op` | `documents` or `query` |
| `model`, `revision`, `dimension` | those of the configuration |
| `settings` | an object with a string for each setting, in the order of the names |
| `files` | the paths of the lines `file` of the configuration, in their order: the files the user named with `-f` and `-x` as what the command depends on, which aildb has checked before it started the command ([above](#which-commands-are-run)). A provider that starts a program of its own can refuse one that is not among them, as `aildb-llama` does; another need not look at it |
| `scratch` | only where the system has no path for the standard input of a program, which is Windows: the path from the root of a file in `.aildb/scratch`, empty and the user's alone, which aildb made for this request and removes after it, for a provider that must give a program of its own bytes by a path; or `null` if aildb could not make the file, and the provider is then to write its texts to no other file ([below](#the-file-of-a-request)). A request that has no such member is not one of aildb on such a system |
| `texts` | the texts, strings of well-formed UTF-8: up to `batch` of them for `documents`, exactly one for `query` |

The answer is one object of JSON:

```
{"aildb":1,"embeddings":[{"index":0,"vector":[0.013,-0.27,...]},{"index":1,"vector":[...]}]}
```

`embeddings` has one object for each text, in the order of the texts;
`index` is the place of its text in the request, from 0, and `vector`
the numbers of its vector. Blanks and other members are allowed, and the
members may stand in any order.

## What is checked of an answer

`provparse` reads an answer where it enters aildb, and an answer that
fails one check is refused whole: no vector of it is kept.

| Check | Refused as |
|---|---|
| the bytes are one object of JSON | not one object of JSON |
| `aildb` is the number 1 | not of version 1 of the protocol |
| `embeddings` is an array of objects, each with a number `index` and an array `vector` | no embeddings, each with an index and a vector |
| there are as many as there were texts | not as many vectors as there were texts |
| each `index` is the place it stands at | a vector that is not at the place of its text |
| each vector has `dimension` elements | a vector that has not the dimension of the index |
| each element is a number, and finite when it is rounded to the nearest binary32 | an element that is no finite number |
| no vector is all zeros when it is rounded | a vector that is all zeros |

The last two are what `build` asks of a vector
([format.md](format.md)), made by the same function, `normwide` of
`src/lib/norm.aiw`: a vector that passes here is one that a snapshot can
hold. A number is read as the nearest double and rounded to the nearest
binary32, a tie to the even one, as the vectors of the example are
([example.md](example.md#embeddings)). The vectors are kept as the
provider gave them; `build` and the command `index` divide them by their
norm.

The order is checked by the index of each vector and not taken on
trust, since a provider that answers a batch in another order would
give every chunk the vector of another, and nothing after it could tell.

## How a provider is run

A provider is a **command**: the lines `arg` of the configuration. For
each request aildb starts it once, directly and not through a shell, by
its path if the first argument has a slash and else found in `PATH`,
with the environment aildb was started with. The request is its stdin
and the answer what it prints on stdout; what it writes to stderr is
kept for a message. No service listens and no socket is opened by
aildb.

- **One process a request.** A request for documents has up to `batch`
  texts, so an index of many chunks is many runs of the command, one
  after the other, and a search is one. A provider that loads a model
  loads it each time. `batch` is what trades that against the size of a
  request: 32 if the configuration does not say, 1024 at most.
- **Time.** A run may take `timeout` milliseconds, 120000 if the
  configuration does not say. After that the process is killed (SIGKILL)
  and the request has failed. A provider that starts a program of its
  own is to make that program end with it, as `aildb-llama` does.
- **A provider ends with aildb.** The kernel is told to kill the
  provider when the `aildb` that started it ends (`procheld` of AIL), so
  a command that is itself killed, by `aildb-mcp` when the time of a
  call is over or by anyone, leaves no provider running. With a
  provider that holds its own program the same way, the whole chain
  ends.
- **What it reads and writes are files with no name**, not pipes: the
  request is there whole before the provider starts, and the provider
  never waits for aildb to read what it prints. Such a file is in
  memory on Linux; on Windows it is in the directory for temporary
  files for as long as it is open.
- **A run has failed** if the command could not be started, ended with a
  status other than 0, was ended by a signal or took too long; and if
  it ended with 0, if its answer is refused by a check above. A provider
  says why it failed in a line on stderr and ends with a status other
  than 0; the first line it said, 400 bytes of it at most, is put after
  the reason. What a provider says when it ends with 0 is not shown.
- **Nothing is kept of a failed request**, and no request after it is
  made: `provdocs` gives all the vectors it was asked for or none.

| Reason | Is |
|---|---|
| the provider could not be started | no such program, or one that may not be run (the status 127), or no process could be made |
| the provider ended with the status N | N is not 0 |
| the provider was ended by the signal N | on Linux. Windows has no signals, and the words there are of what a user can look for: `was killed`; `was ended by a fault of its own, the one that is the signal N on Linux`, for a fault of memory, of a division or of an instruction; and for every other way Windows ended the program, `was ended by Windows as it started or ran, as a program is that needs a library (.dll) which is neither beside it nor in a directory of PATH`, which is what a `llama-embedding` built with MinGW says without the libraries of MinGW beside it |
| the provider took longer than it may | it was killed after `timeout` |
| the file that the provider was given for its texts could not be removed and is left | with its path: the file of the request ([below](#the-file-of-a-request)) is still there a second after the provider ended. It is said before every other reason, and for a provider that answered well too |
| a text that is not well-formed UTF-8 | the query, before anything is asked |

## The file of a request

A provider reads its request on stdin and may give it on to a program
of its own the same way. Where that program takes a path alone, as
`llama-embedding` does, Linux has `/dev/stdin` for it and nothing is
written to a disk. Windows has no such path, and the texts must be in
a file with a name for as long as the program reads them. They are
texts of the indexed directory, so the file has one owner, aildb,
which is still there when a provider that took longer than `timeout`
was killed:

- **The files are in `.aildb/scratch`**, a directory that holds nothing
  else. It is on the volume of the index, is made by the first request
  that needs it, and is opened as `.aildb` and `cache` are: from the
  directory above it, with no link followed, and kept open. What is in
  it is not looked at when an index is opened, since it changes while
  other commands run; a link or a file at the name `scratch` is
  refused like any other.
- **aildb makes the file and removes it.** Each request has two files
  there: `request.` with sixteen digits and `.lock`, made first,
  locked, and held open with its name kept; and the same name
  without `.lock`, the file of the texts, made empty after it. Both
  are new (`O_EXCL`), with a name from the random numbers of the
  system. Once both are there the lock is written with the record of
  the request, one line, `aildb-request 1` and the name of the file
  of the texts; only then does the request name the file. So a
  record is never beside a file that its request did not make. The
  request
  names the second, its member `scratch`. The provider opens it and
  writes, and leaves it: aildb removes it when the provider has ended
  or was killed, asking again for a second while Windows refuses, as
  it does while a program that was killed still has the file open.
  Only aildb removes it, so only aildb says whether it is gone.
- **Whose they are.** The directory and both files are made the
  user's alone: on Windows with rights of their own, everything for
  the user who runs aildb and no entry for anybody else, and nothing
  taken over from `.aildb`, whose rights may let others read (0x1000000
  of `rt openat` of AIL; on Linux the modes 0700 and 0600). The
  provider and its program run as that user and open the file by its
  path.
- **A directory `scratch` that was there before** keeps its rights,
  and is taken only if nobody but the user can change it: its owner
  is the user, the system or the administrators, and no entry of its
  rights lets anybody else make a file in it, remove one, or change
  the directory or its rights (the same flag of `rt openat` asks, of
  what it opens; on Linux the owner and the mode, with no bit to
  write for the group or the others). That others may read it is no
  reason to refuse it. The rights of a file say who may open that
  file; whose file a name leads to, when the provider and its program
  open it after aildb, is said by the rights of the directory. One
  that somebody else may change is left as it is, nothing in it is
  looked at or removed, and the request says that it has no file
  (below). A directory that was made where other accounts have rights
  that are handed down, by `mkdir` and not by aildb, is such a one.
- **A run of aildb that is killed itself** leaves the two files. The
  next request to the provider of that directory, of any process,
  looks at the names in `scratch` that are a lock of a request, whole:
  `request.`, sixteen digits of `0` to `9` and `a` to `f`, `.lock`. One
  that can be locked is of a process that is gone, and if it holds
  the record of its own name and nothing else, its file and then the
  lock are removed; one that is held is of a request that is still
  asked. Nothing else is removed: not a file named like the file of a
  request without its lock, and not two files with the names of a
  request whose lock is empty, holds other bytes or the record of
  another name. The lock with its record is what says that a request
  made the file, and that in a directory in which nobody but the user
  makes a file. A run that was killed after it made its lock and
  before it wrote the record leaves an empty lock, and beside it no
  file, an empty file, or a file that had the name before; nothing
  removes them, and none holds a text of the request, since a
  provider is given the path only after the record is written.
- **A loss of power** is not what the record is for. The order above
  holds for a process that ends, whose written bytes the system
  keeps. The system is asked to give the record to the disk before
  the request names the file, and what it answers is not asked; the
  directory is not given to the disk, and neither is what a provider
  writes. After a loss of power a lock may be empty or hold a part
  of its record beside a file with texts of the directory, and the
  two are then left, like every two files without a record, for the
  user to remove; a lock that has its record has its file removed by
  the next request.
- **A file that cannot be removed** is a failure of the request, status
  7, with its path, also when the provider answered well; its lock is
  left with it, so the next request tries again. One that cannot be
  removed for less than the second is no failure.
- **A file that cannot be made**, because `scratch` cannot be made or
  written to, or is not the user's alone to change, does not end the
  command: the request says `"scratch": null`. A provider that needs no file, `aildb-ollama`, answers as
  ever. `aildb-llama` refuses such a request before it writes a text
  anywhere, with status 1, which is status 7 of the command. No
  provider of aildb writes texts of a request of aildb outside
  `scratch`. When a provider ended with a status and its request had
  no file, the line of the command says why after the line of the
  provider, with the path:
  `; aildb gave the request no file in DIRECTORY/.aildb/scratch,` and
  then one of these. For the directory: `a directory that was there
  and that another account may change`, or `which it could not make
  or open:` and the error. For a directory that was opened and in
  which the files of this request could not be made, as one whose
  rights refuse the user a new file: `where it could not make the
  lock of a request:`, `where it could not take the lock of a
  request:`, `where it could not make the file of a
  request:`, `where it could not write the record of a request:` or
  `where it could not make a name for one:`, each with the error of
  the system, or `where each of eight names it made for one was taken
  or had a lock that another process held or removed`. Another name
  is tried only for what another name may mend, which is what that
  last line counts; a lock that cannot be taken for another reason
  ends the request's file at once. And for a directory that was
  opened and for which the system gave no path that stays on it:
  `which it opened and could not have the path of`. A provider that
  answers without a file is told nothing and nothing is said.
- **On Linux** a request has no such member and nothing of this is
  done.

`tests/provider_scratch.aiw` shows each of these, and a file that another
process holds open for less and for more than that second, on both
systems, with a provider that
leaves its file, one that is killed when its time is over, the files
of a process that is gone beside those of one that is there, beside
files with the names of a request whose lock has no record of it, and
beside files that are nearly named like them, a directory at the name
of the file for good and for a while, a directory in which the lock of a
request cannot be made, a lock that a process has and one that cannot
be taken (both answered by the test in the place of the system,
`provsas`), and no directory to make the file in.

## `aildb-llama`: a model file, run by llama.cpp

```
aildb-llama -m MODEL -x PROGRAM [-- ARGUMENT...]
```

`MODEL` is a model file of llama.cpp (GGUF) and `PROGRAM` the program
`llama-embedding` of llama.cpp, by its path from the root. The adapter
looks for no program in `PATH` or in the current directory, which would
be those of each search: a name that is no path from the root, and no
`-x`, end it with status 2 and a line that says so. `aildb index` finds
the program once and writes the path, and allows the command with it:

```
aildb index DIRECTORY -i MODEL -d DIMENSION -x llama-embedding -- aildb-llama -m FILE -x llama-embedding
```

The two `-x` are both needed, and the adapter holds to it. The one of
`aildb index` is what has the program looked at before every search:
the file its path leads to, and its bytes if it lies in the indexed
directory. The one of the adapter says which program is run. A program
that is named to the adapter alone, by a path from the root, would be
no more to aildb than a word among the arguments, and a file of the
directory at that path could be changed without the command being
refused. So the adapter runs `PROGRAM` only if the request names the
same path among its `files`, and else ends with status 1, which is
status 7 of `aildb index`, and this line:

```
aildb-llama: the program is not one of the files this index was set up with, and was not run: /home/me/project/llama-embedding; name it to aildb too: aildb index -x PROGRAM ... -- aildb-llama -x PROGRAM ...
```

For each request the program is started once:

```
PROGRAM -m MODEL -f /dev/stdin --embd-separator SEPARATOR --embd-output-format json --embd-normalize -1 ARGUMENT...
```

On Windows, which has no path for the standard input of a program,
the texts are written to the file that the request names, its member
`scratch` ([above](#the-file-of-a-request)), and the path of that file
is what follows `-f`. The adapter opens the file, which aildb made,
and makes none; it writes the texts last, when the arguments and the
three files the program is started with are there, and leaves the
file to aildb, which removes it. A request that names a file has its
texts written there on Linux too. A request that says it has none,
`"scratch": null`, is refused on Windows before a text is written:

```
aildb-llama: the request has no file for the texts, which this system needs one for, and none is made elsewhere: aildb could not make it in the directory scratch of the index
```

Only a request of Windows without the member, one that is given to
the adapter by hand, has the file made in the directory of the user's
temporary files (`rt temp` of AIL). The adapter removes that one
itself on every way out, asks again for a second while Windows
refuses, and ends with status 1 and no answer, whatever the program
printed, if the file is still there:

```
aildb-llama: the file of the texts could not be removed and is left: C:\Users\me\AppData\Local\Temp\ail84cc419f06aa6771.tmp
```

It is left if the adapter is killed, which by hand nothing does after
a time. On Linux nothing is written to a disk otherwise. The texts are those of the request, each after the value of the
setting `document_prefix` for `documents` or `query_prefix` for `query`,
if the configuration has that setting, with `SEPARATOR` between two of
them, a text that none of them has. The vectors go into the answer as
the program wrote their numbers. It is asked not to divide them by
their norm (`--embd-normalize -1`): it prints seven decimals, which are
more of a number near 1 than of one near 0.03, and aildb divides by the
norm itself. The arguments after `--` are passed on, for the threads or
the device the model runs on ([below](#on-a-graphics-card-with-cuda)).
Nothing listens anywhere: the model is loaded for each request and gone
after it.

- **`llama-embedding` is built from the sources of llama.cpp.** The
  archives of its releases do not have the program: the one of `b12676`
  (2026-11-24) has `llama-server`, `llama-cli` and others, and no
  program that prints embeddings without a server. `cmake -S . -B build`
  and `cmake --build build --target llama-embedding` in a checkout make
  `build/bin/llama-embedding`.
- **The model file** is any GGUF of an embedding model. The file that
  Ollama keeps for a model is one: the layer of the type
  `application/vnd.ollama.image.model` in the manifest of the model,
  under `~/.ollama/models/manifests/`, names it by its digest, and the
  file is `~/.ollama/models/blobs/sha256-` and that digest.
- **A text of more tokens than the program takes at once** (2048 unless
  `-b` says another number after `--`) is refused by it, and the request
  fails with its line; Ollama cuts such a text instead. A chunk of an
  index is 1500 bytes at most or one line, and a token is at least a
  byte, so it is a long query or a long line that meets this.
- **A line feed at the very end** of what the program reads is taken off
  by it, so the last text of a request loses one if it ends with one. A
  chunk does not end with a line feed.
- **The program ends when the adapter is killed**: it is started with
  `procheld` of AIL, as aildb starts a provider, with the request that
  the kernel kill it when its parent dies, so a request that takes too
  long leaves no llama.cpp behind. Where the kernel refuses that
  request, the program is not started and the adapter ends with 1.
- The status is 0, 2 for wrong usage, and 1 with a line on stderr for a
  request that is none or a program that cannot be started, fails or
  prints no embeddings; the line has the last line the program said.

A configuration for it (`aildb index` writes the file,
[usage.md](usage.md)):

```
aildb	1
provider	llama.cpp
model	nomic-embed-text-v1.5
revision	970aa74c0a90
dimension	768
set	document_prefix	search_document: 
set	query_prefix	search_query: 
arg	/usr/local/bin/aildb-llama
arg	-m
arg	/home/me/models/nomic-embed-text-v1.5.f16.gguf
arg	-x
arg	/opt/llama.cpp/build/bin/llama-embedding
file	/opt/llama.cpp/build/bin/llama-embedding
```

### On a graphics card, with CUDA

aildb and its adapters have no option for a graphics card and are not
built in another way for one: they compute no embedding. Whether the
model runs on the processor or on a card of NVIDIA is decided where
`llama-embedding` is built, by an option of llama.cpp:

```
cmake -S llama.cpp -B llama.cpp/build-cuda -DCMAKE_BUILD_TYPE=Release -DGGML_CUDA=ON
cmake --build llama.cpp/build-cuda --target llama-embedding -j
```

That needs the CUDA Toolkit of NVIDIA, whose compiler `nvcc` cmake must
find (`-DCMAKE_CUDA_COMPILER=/usr/local/cuda/bin/nvcc` names one that
is not in `PATH`), and the build takes minutes where the one for the
processor takes less. The program in `build-cuda/bin` is given to
`aildb index` like the other, with both `-x`:

```
aildb index DIRECTORY -i MODEL -d DIMENSION -x /path/of/build-cuda/bin/llama-embedding \
    -- aildb-llama -m FILE -x /path/of/build-cuda/bin/llama-embedding
```

- **Nothing is to be said for the card to be used.** A program built
  with CUDA puts all layers of the model on the card by itself (`-ngl`
  is `auto` without a word), so the command above is that of the
  processor with another program.
- **The processor, with that program:** `-- --device none` after the
  command of the adapter (`... -x PROGRAM -- --device none`). `-ngl 0`
  is not the way: the program of `b12676` built with CUDA ended with
  `CUDA error: invalid argument` and the signal 6 when it was given the
  32 texts of a request with it.
- **Another program or another argument is another identity**
  ([above](#the-identity-of-a-configuration)): a directory that was
  indexed on the processor is embedded again, whole, when it is given
  the program built with CUDA, and again when `--device none` is added.
  The vectors of the card are not those of the processor to the last
  digit, so the scores of the same search differ a little, and two
  results whose scores are close may change places; with
  `--device none` the program built with CUDA gave the scores of the
  one built without.
- **A search pays for the card each time.** The model is loaded for
  each request, on a card too, so the gain is in the first index of a
  directory, which is many requests of many texts, and not in a search,
  which is one request of one text.
- A program built with CUDA needs the libraries of CUDA and the driver
  where it runs. Without a card it can use, llama.cpp says so and runs
  the model on the processor.

**On Windows** the adapter was run with `llama-embedding` of llama.cpp
`b12676` built with gcc 16.1.0 of MSYS2 for the processor, and the
model file of `nomic-embed-text`, on 2026-11-28 on Windows 11 Pro build
26300: an index of three files was published in 5759 ms, each of
three searches by text ranked first the file that answers it, and no
file of a request was left, after a search that took longer than its
`timeout` neither. A program built so needs the libraries of MinGW
beside it (`libstdc++-6.dll`, `libgcc_s_seh-1.dll`, `libgomp-1.dll`,
`libwinpthread-1.dll`); without them Windows does not load it.

## `aildb-llama-server`: a model that a llama-server holds loaded

```
aildb-llama-server [-e ENDPOINT]
```

`aildb-llama` starts a program for every request, and the program loads
the model before it embeds a text: for the one text of a search that
load is most of the time, on a graphics card above all. `llama-server`
of llama.cpp is a process that loads a model once and answers over
HTTP. This provider asks one that you started and left running:

```
llama-server -m ~/models/nomic-embed-text-v1.5.f16.gguf --embedding --port 8080 -c 2048 -b 2048 -ub 2048
aildb index ~/src/project -i nomic-embed-text -d 768 -n llama-server -s 'document_prefix=search_document: ' -s 'query_prefix=search_query: ' -- aildb-llama-server
```

The texts of a request are sent to `/v1/embeddings` of the server, with
the prefix of the operation as above, and the vectors go into the
answer as the server wrote their numbers, each with the index the
server gave it. `ENDPOINT` is where the server listens, `http://` or
not, an IPv4 address or `localhost`, and a port or not: the port of an
address that names none is 8080, so `-e localhost` is
`http://localhost:8080`, and without `-e` the address is
`http://127.0.0.1:8080`, where llama-server listens if it is told
nothing. An address with a path, as `http://localhost:8080/team-a`, is
refused with the status 1, also for a request of no texts: every
request is to `/v1/embeddings` at the host and port, so the path would
not be asked, and a server behind a path of a proxy is not reached by
this provider. A slash at the end is no path. The status is 0, 2 for
wrong usage, and 1 with a line on stderr.

- **aildb starts no server and ends none.** With no server at the
  address the provider ends with a line that says how one is started,
  and the command with the status 7; the index is what it was:

  ```
  aildb: p: the provider ended with the status 1: aildb-llama-server: no llama-server answers at http://127.0.0.1:8080 (error 111): start one with the model file of this index and leave it running, as in: llama-server -m MODEL.gguf --embedding --port 8080
  ```

  Nothing falls back to a process a request. Whoever wants nothing
  running between two searches keeps `aildb-llama`.
- **The server must have been started with `--embedding`**, and with
  a batch as large as the longest text: `-b` and `-ub` are 512 tokens
  if nothing is said, and a server so started refused a chunk of 573
  tokens, which the provider passed on and `aildb index` ended with 7:

  ```
  aildb: d2: the provider ended with the status 1: aildb-llama-server: the server refused: status 500 {"error":{"code":500,"message":"input (573 tokens) is too large to process. increase the physical batch size (current batch size: 512)","type":"server_error"}}
  ```

  `-c 2048 -b 2048 -ub 2048` is what nomic-embed-text reads at most. A
  text longer than that is refused the same way, and nothing is cut
  for the server: a query of 27,200 bytes, 5602 tokens, ended
  `aildb search --text` with 7 and `the server refused: status 500`
  with `input (5602 tokens) is too large to process` (2026-12-01,
  the server of llama.cpp at build 12855 from the image
  `ghcr.io/ggml-org/llama.cpp:server-cuda`, on Linux with the model
  on an NVIDIA GeForce RTX 3050 Laptop GPU, started with those three
  options; by hand, with the index of two files made through the
  same server). That is of that server and those options: the limit
  is the server's, in tokens, and of what it is sent, which is the
  text after the setting `document_prefix` or `query_prefix`. So it
  is of both operations. A chunk of an index is at most 1500 bytes,
  but a prefix may have up to 4095, and a chunk with a long prefix,
  or a server started with a smaller context or batch, is refused as
  that query was, which ends `aildb index` with 7. A
  card is a matter of how llama.cpp was built and of the server's own
  arguments, as [above](#on-a-graphics-card-with-cuda).
- **Which model the server holds is yours to see to.** The request
  names the model of the index, and the server answers with the one it
  was started with; nothing compares the two, as nothing compares what
  Ollama keeps under a name. A server with another model of the same
  dimension gives vectors that the index takes and that find nothing.
- **The endpoint is an argument of the command**, so it is of the
  identity of the configuration: an index is made and searched through
  the same server address, and a directory that was indexed with
  `aildb-llama` is embedded again when its provider becomes this one.
- **A request of no texts** is answered with no vectors and the server
  is not asked, since it refuses such a request.
- **A text longer than the model reads** is sent as it is; what the
  server says of it is passed on, with the status 1.

`adapters/lib/ollama.aiw` is the address and the request of HTTP here
too.

**What it was run against** (2026-11-29, Windows 11 Pro build 26300 on
an Intel Core i7-12700H with 32 GB, NTFS, the model on the processor):
`llama-server` and `llama-embedding` of llama.cpp at its tag `b12676`
(`d35dc4d`), built there with CMake and gcc 16.1.0 of MSYS2 as
[install.md](install.md) says, the model file of 274290656 bytes that
Ollama keeps for `nomic-embed-text`, and aildb of `cd7ea4c` compiled
for Windows by AIL 0.2.5. The 13 files of `docs/` were indexed twice,
in two directories: with `aildb-llama` and that `llama-embedding`, and
with `aildb-llama-server` and that server, started with the arguments
above. Each run printed `"records":298`, `"files":13` and
`"embedded":298`.

- **The vectors are not the same bytes**, and the two snapshots differ:
  `aildb-llama` has the program print seven decimals of each number
  before the norm is taken, and the server prints the numbers of a
  vector of the norm 1 in full. Three searches gave the same three
  records in the same order from both, with these scores from
  `aildb-llama` and from the server: for "what happens when a build is
  interrupted" 0.742574, 0.736995, 0.701397 and 0.742578, 0.736995,
  0.701397; for "how is a score computed" 0.776757, 0.705804, 0.702089
  and 0.776766, 0.705799, 0.702546; for "which commands of a provider
  are run" 0.824093, 0.785496, 0.779829 and 0.824090, 0.785499,
  0.779827. The largest difference is 0.000457.
- **The time of a search**, by `tools/search-time.sh DIRECTORY QUERY`,
  which runs `aildb search DIRECTORY --text QUERY -k 1` five times and
  prints the milliseconds of each run and their median, from the start
  of the command to its end. For the directory of `aildb-llama`, with
  no server running, three runs of the script had the medians 2135,
  2202 and 2042 milliseconds; for the directory of the server, with
  the server running, 751, 705 and 735. The first is the model loaded
  for the one text of the query; the second is the start of two
  programs, a request of HTTP and the query embedded by a model that
  is loaded. Not measured: a card, where the load is a larger part.
- **With the server ended** between two searches, the second ended with
  the status 7 and the line above that says how one is started, `check`
  took the snapshot, and `.aildb\scratch` was empty.

Not run: Linux with a real server (the tests there run against
`build/embed-fake`), a card, a server on another machine.

## `aildb-ollama`: a model that Ollama serves

```
aildb-ollama [-e ENDPOINT]
```

The texts of a request are sent to `/api/embed` of Ollama for the model
of the request, with the prefix of the operation as above and with
`truncate`, so that Ollama cuts a text that is longer than the model
reads. `ENDPOINT` is where Ollama listens, `http://` or not, an IPv4
address or `localhost`, and a port or not; without `-e` it is the
environment variable `OLLAMA_HOST`, or `http://127.0.0.1:11434`. The
vectors go into the answer as Ollama wrote their numbers. This provider
needs the service of Ollama to run; it is here for whoever has it
running already. The status is 0, 2 for wrong usage, and 1 with a line
on stderr.

`adapters/lib/ollama.aiw` is the address and the request, which
`build/embed` of the example uses too.

## A provider of your own

Any program that reads the request on stdin and prints the answer is a
provider; the line `arg` names it. In Python, with a model that
sentence-transformers runs:

```python
#!/usr/bin/env python3
import json, sys
from sentence_transformers import SentenceTransformer
request = json.load(sys.stdin)
prefix = request["settings"].get(request["op"] + "_prefix", "")
model = SentenceTransformer(request["model"])
vectors = model.encode([prefix + text for text in request["texts"]])
json.dump({"aildb": 1, "embeddings": [
    {"index": i, "vector": [float(x) for x in vector]}
    for i, vector in enumerate(vectors)]}, sys.stdout)
```

This one was not run for this page; the two above were.

## What was checked

`make test` runs the protocol without a model and without a service:
`tests/provider_command.aiw` asks `build/provider-fake`
(`tests/lib/provfake.aiw`), a provider whose vectors are the number of
bytes of a text and their sum, for five documents in requests of two and
for a query, and then a provider that answers wrongly in each way, ends
with a status, takes longer than 200 ms, is not there and is ended by a
signal. `tests/adapter_llama.aiw` runs `aildb-llama` with
`build/llama-fake` in the place of `llama-embedding`, a program that
prints in the layout the real one printed on 2026-11-24, and
`tests/adapter_ollama.aiw` runs `aildb-ollama` against the service of
the example's test. `tests/cli_index_trust.aiw` is the rule of which
commands are run, with `tests/lib_trust.aiw` for its key and its file:
among its cases a script given to `/bin/sh` and named with `-f`, which
is searched from another directory and refused once its bytes change,
and `aildb-llama` with `-x llama-embedding`, found in one `PATH` and
searched with another in which that name is a program that leaves a
file, which is not run, and a program of the directory that is given to
the adapter alone, which is not run either, and named to both is run
until its bytes change, and the file of the allowed commands in the
indexed directory, directly, through a link, by `HOME` and as a copy
with the line of an allowed command in it;
`tests/kill_index.aiw` kills a run whose provider hangs and finds the
provider gone. `make dist-check` on the archive of `b4b52aa`
(2026-11-24, in `debian:stable-slim`, where `HOME` is `/root`) indexed
and searched a directory by text with the rule in force.

On 2026-11-24, on an Intel Core i7-12700H with Linux 7.0.0, with the
command `ail` of AIL at `d9e069e`, both adapters were given a request
for two documents by hand, with the model file of nomic-embed-text that
Ollama 0.40.17 keeps (its digest starts with `970aa74c0a90`):
`aildb-llama` with `llama-embedding` built from llama.cpp `b12676`, and
`aildb-ollama` with that Ollama. Both ended with the status 0 and an
answer of two vectors of 768 numbers with the indexes 0 and 1; with a
model file that is not there `aildb-llama` ended with 1 and the line
`main: unable to load model` of the program, and `aildb-ollama` with a
model Ollama does not have ended with 1 and its `status 404`. A program
started by `aildb-llama` was gone after the adapter was killed. After
`-x` of `aildb index` was written, the same day, a directory of two
files was indexed with `-x llama-embedding -- aildb-llama -m FILE -x
llama-embedding` and that program in `PATH`, and then searched from
another directory with a `PATH` that names no directory: the search
answered, with the program that the configuration has by its path. With
the adapter of `b4b52aa`, the same day, the program given to the adapter
alone by its path from the root ended `aildb index` with status 7 and
the line above, and the command with both `-x` indexed the directory
and was searched as before.

On 2026-11-26, on the same machine, whose card is an NVIDIA GeForce RTX
3050 Laptop GPU of 4096 MiB (driver 620.70.06), `llama-embedding` of
llama.cpp `b12676` was built a second time with `-DGGML_CUDA=ON`, by
`nvcc` 13.3.73 and linked to the libraries of CUDA 12 that the system
has, and run by the executables of the archive of
aildb 0.1.2 (`b012230`, built by AIL at `4c452d1`) with the same model
file. The directory `docs` of `b012230`, outside a work tree, was
indexed twice, once with the program built for the processor and once
with the one built with CUDA and no argument for it: both runs printed
`"records":234`, `"files":13` and `"embedded":234`, the second in a
small part of the time of the first. The search of
[install.md](install.md) for "what happens when a build is interrupted"
gave the same three records in the same order from both, with the
scores 0.742577, 0.736989 and 0.701406 from the processor and 0.742519,
0.737187 and 0.701346 from the card. The options given again with
`-- -ngl 0` ended `aildb index` with status 7 and `was ended by the
signal 6`, and the index stayed what it was and was searched; given
with `-- --device none` they embedded the 234 chunks again, on the
processor, and the search gave the three scores of the program built
for the processor. With `CUDA_VISIBLE_DEVICES` empty the program said
`failed to initialize CUDA: no CUDA-capable device is detected` and
printed its 32 embeddings with the status 0.

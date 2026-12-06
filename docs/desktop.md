# The window

`aildb` started without a command opens a window, and so does
`aildb gui`. It is the same executable as the commands and the MCP
server, and it calls the library itself: it starts no other program
and asks no server. The window is drawn by iced.

An executable built without the feature `gui`
(`cargo build --no-default-features --features llama`) has no window,
and without a command it prints its usage.

## The targets

At the left are the targets: a directory, which `aildb index` indexes
and a search finds by words, or the file of an index, which a search
finds by a vector. A path is typed and opened, or chosen with
`+ Dir` and `+ File`, the dialogs of the system. A target in the list
is marked `DIR` or `IDX`, is opened by a click, kept at the top with
`Pin` and taken off the list with `Del`, which removes nothing from
the disk.

The list, the target in use, the view in use and the theme are kept
in `gui.json`:

| System | File |
|---|---|
| Linux | `$XDG_CONFIG_HOME/aildb/gui.json`, or `~/.config/aildb/gui.json` |
| Windows | `%APPDATA%\aildb\gui.json` |
| macOS | `~/Library/Application Support/aildb/gui.json` |

The pinned targets are kept, and the twelve others that were opened
last. A file that is not what the window wrote is taken for a first
run. It is written by a file beside it that takes its name.

## The views

**Search.** For a directory, a query in words: the index is refreshed
first, as `aildb search DIRECTORY --text` does, unless `As it is, no
refresh` is on, and the model stays loaded between two searches of
the same directory. For a file, a query vector, numbers with commas.
Both take a number of results, filters with spaces between them
([usage.md](usage.md#filters)) and a recall for an approximate
search. The records are listed with their scores, and the one that is
clicked is shown whole at the right: its name, its fields and its
text.

**Index.** For a directory: the model file, typed or chosen, the two
prefixes, the limits of a chunk, and whether the text is kept, groups
are written and integers of 8 bits are written
([index.md](index.md)). The inputs show what the index has. The
button runs what `aildb index` runs, a bar shows how many files are
done, and at the end the numbers of the run are listed. **Stop** ends
a run before its next part: a run publishes after each 1024 chunks or
so ([index.md](index.md#what-a-run-does-again)), and what it published
is the index, whole; the chunks of the part it was in are embedded
again by the next run, which does what was left.

**Browser.** The file of the target checked whole, as `aildb check`
does, with what it says, and the records of the file, 200 a page,
with the one that is clicked shown whole. **Previous** and **Next**
turn the pages; a page is read without the file being checked again.

**Build.** What `aildb build` takes: the file of the records, a file
of vectors if they have none, the file to write, the dimension, the
measure, integers of 8 bits and groups. The file that was built
becomes the target in use.

**MCP.** How the server of the target is added to a client
([mcp.md](mcp.md)): the line for Claude Code, the lines for Codex and
the object of JSON that other clients take, each with a button that
copies it. The executable they name is the one that is running.

A line at the foot says what is being done, what was done, or the
error of a command with its exit status. While something is being
done the buttons that start work do nothing.

## On Windows

The executable is one of the console, so that a command prints where
it is typed. Started from the desktop, the system makes a console for
it, which the window lets go when it opens. This was not tried on
Windows.

## What was checked

`tests/gui_flow.rs` gives the state of the window the messages that
clicks and keys send, and does the work of each as the window's
thread does: a directory indexed, searched, filtered and browsed, a
file written between two searches, inputs that are wrong, a file
built and searched by a vector, and the settings read back by a
second window. `tests/gui_window.rs` draws every view without a
display, with the simulator of iced, finds the buttons and the inputs
by their text, clicks them and types into them; with
`AILDB_GUI_SHOTS=DIRECTORY` it writes each view as a PNG file.
`tests/gui_settings.rs` is of `gui.json`. All three use the engine of
the tests.

On 2026-12-06 the views were drawn that way on Linux and their
pictures looked at, and the window was opened on a Wayland session
and ran until it was ended. No person clicked through it, the dialogs
of the system were not opened by a test, and it was not run on
Windows or macOS.

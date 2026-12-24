# Kshell: Your new way of navigating your personal computer

Kshell is a small interactive shell written in Rust. It displays the current
directory, lets you edit and recall commands, and runs programs from your
terminal. The entire shell lives in [`src/main.rs`](src/main.rs).

## Run Kshell

Use a Rust toolchain that supports the 2024 edition. From the project directory,
run the following command in a terminal.

```sh
cargo run
```

Cargo builds the project and its [Rustyline](https://docs.rs/rustyline/18.0.1/rustyline/)
dependency. Rustyline handles interactive input, cursor movement, and history.
The Rust standard library handles paths, working directories, and processes.

### Try a session

In this Linux example, the project is in `/home/alex/Kshell`. Everything
through the `$` is the prompt. Type only the text after it.

```text
/home/alex/Kshell$pwd
/home/alex/Kshell
/home/alex/Kshell$cd src
/home/alex/Kshell/src$ls
main.rs
/home/alex/Kshell/src$cd ..
/home/alex/Kshell$echo hello world
hello world
/home/alex/Kshell$exit
```

Run `cargo run` again and press **↑**. You should see `echo hello world`
ready to edit. Kshell skips `exit` when recording history.

## How a command runs

The `use` statements import `DefaultEditor` and `ReadlineError` from Rustyline
and `Command` from the standard library. The only function Kshell defines is
`main()`. It sets up the editor once, then runs one loop iteration per prompt.

### 1. Set up the editor

```rust
let config = rustyline::Config::builder()
    .check_cursor_position(true)
    .build();
let mut editor = DefaultEditor::with_config(config)?;
```

`Config::builder()` starts with Rustyline's defaults. The cursor check asks
the terminal where the cursor is before drawing the prompt. On terminals that
support this query, Rustyline starts a new line if the cursor is partway
across the screen. Try `printf hello` to see why this matters. It prints
`hello` without a trailing newline.

`build()` finishes the configuration. `DefaultEditor::with_config(config)`
creates the editor. Keeping it outside the loop lets successive prompts share
the same command history. The binding is `mut` because reading input and
recording commands update the editor's state.

### 2. Load saved history

```rust
let history = std::env::home_dir()
    .map(|dir| dir.join(".kshell_history"));
```

`home_dir()` returns an `Option<PathBuf>`. If a home directory is available,
`map` runs the closure `|dir| dir.join(".kshell_history")`. The `join` call
builds a path such as `/home/alex/.kshell_history`. Changing directories later
doesn't change this path.

`if let Some(path) = &history` borrows the path so the loop can reuse it.
`path.exists()` lets the first run skip a missing file. If the file exists,
`editor.load_history(path)?` reads it into memory. Without a home directory,
history is available only for the current session.

### 3. Display the prompt and read input

```rust
let prompt = format!("{}$", std::env::current_dir()?.display());
```

Each pass through `loop` calls `current_dir()` again, so the prompt reflects
the last successful `cd`. The path's `display()` method makes it printable,
and the `format!` macro builds a string ending in `$`.

`editor.readline(&prompt)` displays that string and waits for input. The first
`match` decides what to do with its result.

| Result | What Kshell does |
| --- | --- |
| `Ok(line)` | Uses the submitted text as the command line. |
| `Err(ReadlineError::Interrupted)` | `continue` cancels the current input and returns to the prompt. |
| `Err(ReadlineError::Eof)` | `break` leaves the loop. |
| `Err(err)` | `return Err(err)` ends `main()` with the unexpected error. |

### 4. Separate the command from its arguments

```rust
let mut parts = line.split_whitespace();
let Some(command) = parts.next() else {
    continue;
};
```

`split_whitespace()` creates an iterator over words. Each call to `next()`
advances it, which is why `parts` is mutable. For `echo hello world`, the
first call returns `Some("echo")` and leaves `hello` and `world` in `parts`.
If the line contains only whitespace, `next()` returns `None` and the
`else` block skips straight to the next prompt.

### 5. Record the command

Before running the command, Kshell checks `command != "exit"`. The `&&`
operator skips the history call when that check is false.

- `line.as_str()` borrows the full input, including the arguments.
- `editor.add_history_entry(...)?` returns `true` when Rustyline accepts a new
  entry. Its default settings skip consecutive duplicates.
- `editor.append_history(path)` writes new entries to disk. Kshell does this
  after each accepted line, so history survives a restart. A failed command
  also stays in history because recording happens before execution.

**History contains the command text in plain text.** Avoid typing passwords
or tokens as command arguments.

### 6. Choose a built-in or an external program

The second `match` checks `command`. Only the first matching arm runs.

| Input | Action |
| --- | --- |
| `exit` | Break out of the loop and finish `main()` with `Ok(())`. |
| `cd src`, `cd ..`, `cd /tmp` | Change the shell's working directory using a relative or absolute path. |
| `cd` | Go to the user's home directory if available. |
| Anything else | The wildcard arm `_` runs an external program such as `ls` or `pwd`. |

#### Why `cd` runs inside Kshell

Each process has its own working directory. Changing it in a child process
would leave Kshell in the original directory. Instead, Kshell selects a path
and calls `std::env::set_current_dir(dir)` itself. Programs started afterward
inherit the new directory.

```rust
let dir = parts.next()
    .map(std::path::PathBuf::from)
    .or_else(std::env::home_dir);
```

Here `next()` takes the first argument. `PathBuf::from` converts it to an
owned path. If there is no argument, `or_else` calls `home_dir` as a fallback.
If neither provides a path, the shell stays in the current directory.

#### How external programs run

```rust
Command::new(command).args(parts).status()
```

For `echo hello world`, `Command::new("echo")` selects the program and
`args(parts)` passes two separate arguments. A program name such as `echo`
is looked up on `PATH`. You can also give a path such as `./my_program`.

`status()` starts the child process and waits for it to finish. The child
uses the terminal for input and output. Waiting keeps the next prompt from
appearing while the command is still running. Using `spawn()` alone would
return immediately.

## Error handling

`main() -> rustyline::Result<()>` means the shell can finish successfully
with `Ok(())` or return a `ReadlineError`. The empty tuple `()` means there
is no value to return on success.

- **`?`** extracts the value on success. On failure it converts the error
  when needed and returns it from `main()`. For example, a failure to load
  an existing history file stops startup.
- **`if let Err(err)`** handles a failure locally. Kshell uses `eprintln!`
  to print errors to standard error when appending history, changing
  directories, or running a program. The loop can then continue.
- **Exit status** is separate from a launch error. A program can start and
  return a nonzero status. Kshell currently ignores that status.

## Keyboard shortcuts

These keys apply while Rustyline is reading a command at the prompt.

| Keys | Action |
| --- | --- |
| ↑ / ↓ | Browse older or newer entries. Moving past the newest returns to the line you were editing, often blank. |
| ← / → | Move the cursor within the line. |
| Ctrl+A / Ctrl+E | Jump to the beginning or end of the line. |
| Ctrl+U / Ctrl+K | Delete from the cursor toward the beginning or end of the line. |
| Ctrl+R | Search backward through history. |
| Ctrl+L | Clear the screen and redraw the prompt. |
| Ctrl+C | Discard the current input and start a fresh prompt. |
| Ctrl+D | Exit when the input line is empty. |

## Current limitations

- Kshell splits on whitespace. Quotes and backslashes have no special meaning,
  so `cd "My Projects"` cannot select a directory containing a space.
  The `cd` built-in uses only the first argument and ignores any extras.
- Kshell passes characters such as `|`, `>`, `&`, and `*` as ordinary arguments.
  It does not implement pipelines, redirection, background jobs, or wildcard
  expansion.
- Kshell does not expand `$HOME` or `~`. Use `cd` with no arguments to go home.

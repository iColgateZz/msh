# msh

A small Unix shell in Rust, using `rustyline` and `pest`.

```sh
cargo run
echo 'ls | cat' | cargo run -q
```

## Features

- Builtins: `cd`, `exit`, `alias`, `wait`
- External programs, pipes `|`, chains `;` `&&` `||`, background jobs `&`
- Redirects `>` and `2>`
- Expansion of `~`, `.`, `*`, `$NAME`, `$?`, `$(...)`, quotes and `\`
- Variables `NAME=value`
- Commands spanning several lines (open quotes, trailing `|`, `&&`, `||`)
- History in `~/.msh_history`, tab completion, syntax highlighting

## Code map

| Path | Role |
|---|---|
| `src/main.rs` | Read, parse, run loop |
| `src/input/` | Line editor on a terminal, plain stdin otherwise |
| `src/syntax/` | Pest grammar and syntax tree |
| `src/shell/` | Execution: aliases, expansion, pipelines, builtins |
| `src/sys/`, `native/glob.c` | C calls: `glob`, `fork`, `waitpid`, `signal` |

## Tests

```sh
cargo build --release
tests/run.sh target/release/msh
nu tests.nu target/release/msh
```

`tests/run.sh` takes the binary as an argument, so any shell can be tested with it.

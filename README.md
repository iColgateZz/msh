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
- Commands spanning several lines (open quotes, trailing `|`, `&&`, `||`, `\`)
- History in `~/.msh_history`, tab completion, syntax highlighting

## Code map

| Path | Role |
|---|---|
| `src/main.rs` | Read, parse, run loop |
| `src/input/` | Line editor on a terminal, plain stdin otherwise |
| `src/syntax/` | Pest grammar and syntax tree |
| `src/shell/` | Execution: aliases, expansion, pipelines, builtins; `&`, `$(...)` and builtins in a pipe run in a forked copy of msh |
| `src/sys/` | C calls: `glob`, `fork`, `waitpid`, `signal` |

## Tests

```sh
cargo build --release
tests/run.sh target/release/msh
nu tests.nu "$PWD/target/release/msh"
```

Both suites take the binary as an argument, so any shell can be tested with them.
`tests.nu` changes into temporary directories before running the shell, so it needs an absolute path.
`tests/run.sh` resolves the path itself, so a relative one works there.

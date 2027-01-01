# Language servers

Errors, definitions, uses, new names and fixes from the language servers that stand on this Mac. Usta installs none.

## Sub-features

- `lsp-start`: starts by itself only where the checks were approved, elsewhere one line asks.
- `lsp-errors`: errors under the text, `f8` walks them.
- `lsp-words`: offers words while one types.
- `lsp-definition`: goes to the definition and lists the uses.
- `lsp-rename`: gives a new name everywhere.
- `lsp-fix`: offers fixes.
- `lsp-format`: formats a file, on save when chosen for the language.
- `lsp-missing`: a missing server shows the command that installs it.

## How to get to it (user POV)

- Open a file of Rust, TypeScript, Go, Swift, Dart or Python. `f12`, `shift-f12`, `f2`, `cmd-.`, `cmd-t`, `cmd-shift-o`.

## Driving it with the driver

One picture: `scripts/play.sh feature language-servers`.

Preconditions:

- A real project with `--data` and its server on this Mac. The tests pretend one: `crates/ade-lsp/tests/all/pretend.rs`.

Steps:

- **Closest path.** `cargo test -p ade-ui --features driver --test all tongue` drives the same editor with a pretended server.

## Gotchas

- A server runs code of the project. Never allow one in a folder of a stranger.
- While an agent works the check of the project waits for the end of its turn.
- Format on save has no switch in Settings, only the palette turns it.

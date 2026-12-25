## Progress

- 2026-12-25. The first piece of the editor: the text knows its language and its colours. Fourteen grammars of the kit and one of Dart; the name of a file gives the language (`editor::langs`). Nothing of it is on the screen yet. The grammars are about 18 MB by the probe, so they stand behind the feature `code` of `ade-ui`. It is off in a release until the page of code opens for everybody in 0.8.0: then `bundle-macos.sh` has to ask for it. `driver` turns it on, so clippy sees the crate with and without it and the tests run with it. Without the grammars the lexer paints every language it knows. By hand: `cargo run -p ade-ui --features code`, and the measurement of typing needs `--features code` too.
- The chat and the diff keep the lexer of Usta: it needs no whole file and paints a line of a diff.

## Design

- Code in the editor has the colours of the chat: `look/code.rs` gives every name a grammar can say one of the roles of `[code]`, so a look needs nothing new. The number of a line is `ink.off`, the line of the cursor `ground.inset`, a warning is quiet and only an error is red.

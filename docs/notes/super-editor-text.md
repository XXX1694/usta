## Progress

- 2026-12-25. The first piece of the editor: the text knows its language and its colours. Fourteen grammars of the kit and one of Dart; the name of a file gives the language (`editor::langs`). Nothing of it is on the screen yet. The program grows by the grammars, about 18 MB by the probe; the size of the image before and after is still to be measured on a release build.
- The chat and the diff keep the lexer of Usta: it needs no whole file and paints a line of a diff.

## Design

- Code in the editor has the colours of the chat: `look/code.rs` gives every name a grammar can say one of the roles of `[code]`, so a look needs nothing new. The number of a line is `ink.off`, the line of the cursor `ground.inset`, a warning is quiet and only an error is red.

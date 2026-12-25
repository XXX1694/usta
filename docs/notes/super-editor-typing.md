## Progress

- 2026-12-25. The second piece of the editor: typing. A bracket, a quote and Enter ask whether they are typed in code, in a text or in a comment. The kit answers with a parse of the whole file on the main thread, up to 5 ms for a key; `editor::typing` answers from the line of the cursor and from what is left open above it (`editor::opens`), and reads again only from the line that changed. In the probe Enter went from 9 to 1.7 ms in a file of 10,000 lines; `tests/perf/editor.rs` measures it in the real field with a budget of 8 ms.
- A file keeps its own indent: tabs or the step its lines have. An empty one gets the usual one of its language.
- SQL, C, Ruby, Java, Less and a Dockerfile have no grammar in the program and are painted by the lexer of the chat (`editor::lexed`).
- In Rust an apostrophe is not doubled, it begins a lifetime. In Markdown and in plain text nothing is doubled.

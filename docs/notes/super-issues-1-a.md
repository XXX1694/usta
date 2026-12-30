## Changelog

- One folder is one project, also when its path is written with a slash at its end.
- A comment on a line of a file with a space in its path points Claude at that file and that line.

## Progress

- **Б-60, the lists of crates.** `docs/CRATES.md` lacked `ade-acp`, `ade-forge`, `ade-lsp`, `ade-services` and `ade-small` and named `ade-host` twice; `CLAUDE.md` lacked `ade-acp`, `ade-lsp` and `ade-services`. Both name all 22 members once now. `crate_lists::every_member_of_the_workspace_stands_once_in_both_lists` compares them with `[workspace] members` and says what is missing, what stands twice and what is no member.
- **Б-61, one folder is one project.** A folder the person picks was already brought to its real path (`ade_project::detect`); the store compared the text and the comparison of paths in the window does not see a slash at the end. `Project::new` and the store write a root one way now (`written_one_way`: no slash at the end, no doubled slash, no `.`), the owner of a folder is looked up by the path and not by its letters, and a move of a project takes along sessions whose folder was kept with a slash. `store_roots::one_folder_written_in_several_ways_is_one_project`, `store_roots::a_folder_kept_with_a_slash_at_its_end_is_known_without_it`, and the window: `projects::adding_a_folder_detects_its_stack_and_a_missing_folder_is_reported`. Two projects of one folder that an old store may already hold are not joined: no way of the window made them.
- Whoever releases: the line of Known issues about `/work/app` and `/work/app/` is over.
- **Б-62, a path with a space is a mention.** A comment on a line was written as `"docs/release notes.md":3`, which Claude Code does not read as a file. It is `@"docs/release notes.md#L3"` now, the form the editor already gives to the chat (`enclosed::with_lines`). Which form the agent reads was seen on Claude Code 2.1.358 against a local stand-in for the API and stands in `.ade/docs/claude-code-notes.md`: the lines belong inside the quotes, `@"…":3` reads the whole file and loses the line. `panel::changes::comment::tests::a_comment_points_at_its_file_and_line`.
- Known, not changed: `@src/lib.rs:42`, the form of a path without a space, is only read as words: Claude Code attaches nothing for it and opens the file itself. `@src/lib.rs#L42` would attach the line, also for a comment on a removed line, where the line of that number is another one by now.
- Whoever releases: the line of Known issues about `"path with space":12` is over.

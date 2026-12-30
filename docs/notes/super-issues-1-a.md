## Progress

- **Б-60, the lists of crates.** `docs/CRATES.md` lacked `ade-acp`, `ade-forge`, `ade-lsp`, `ade-services` and `ade-small` and named `ade-host` twice; `CLAUDE.md` lacked `ade-acp`, `ade-lsp` and `ade-services`. Both name all 22 members once now. `crate_lists::every_member_of_the_workspace_stands_once_in_both_lists` compares them with `[workspace] members` and says what is missing, what stands twice and what is no member.

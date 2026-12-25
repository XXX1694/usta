## Changelog

- The line of proof never calls a part of the tests all of them: "Some tests passed. The rest was not run." A run without a single test did not pass, a missing program is not a failed test.
- It says which check was not run since the last change, and stops saying that a check failed when it was repaired and passed.
- "Nothing changed since" goes away for good when a file changed, also after a commit or a pull.

## Progress

- `proof/reach.rs` reads how much a run takes: anything it does not know counts as a part. A folder of the project is a part too (`place.rs` follows the shell from command to command). `standing.rs` decides what holds, what is stale and what answers for what: only the same runner in the same folder, or the project's own check called tests.
- A check of the project is taken by its name: if "tests" of a project runs one package, that is what the project calls its tests.
- The proof keeps the commit of the end of its turn (`head`), `ade_git::paths_since` names what came after it. A change that was seen once is written into the proof.
- `cargo test` in a workspace whose root is a package itself runs only that package, and nothing in the command says so: it still counts as the whole.
- The code of a failed command is read from what Claude Code says ("Exit code 127").

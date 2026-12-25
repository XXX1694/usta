## Changelog
- Merge requests of GitLab stand in Changes the same way, through `glab`.

## Progress
- `ade_forge::Lab` is the door of GitLab. Its answers in the tests are written after the documentation, no real GitLab was asked. A server other than gitlab.com is asked only when `glab` is signed in there, and never with a token from the environment.
- `ade-forge/tests/all/live.rs` runs the door of GitHub against a real repository: `USTA_LIVE_REPO`, `USTA_LIVE_RED`, `USTA_LIVE_GREEN`, `USTA_LIVE_ISSUE`, then `cargo test -p ade-forge --test all -- --ignored live::`.
- Jobs of one run are started again with one `--failed`: after the first `--job` GitHub refuses the second.
- In a fork Open PR leads to the page of GitHub, because `gh pr create -R` would open it inside the fork.
- A name somebody else chose (an issue, a check) never goes into the message box as it is: `forge/asks.rs` keeps it in the file or strips it.
- The door `Part::Links` waits for the mark of foreign text (T-03) and for the cleaning of `given/`.

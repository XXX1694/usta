## Changelog

### Fixed

- Whoever is signed in with `gh` while git does not ask it is no longer sent to sign in again, to a window that closed by itself. Usta offers the one command that joins the two, `gh auth setup-git`.
- A sign-in to a GitLab of your own names its address on the button and over the terminal.
- "Open a new PR in the browser?" says that new commits are pushed first.
- "Night queue on the phone" in Settings says what the phone sees and where the conversation is kept.
- New session says that Gemini CLI was not tried yet with a real one.

## Progress

- `around::way_to_be_known` decides after a push that GitHub refused over https: nobody signed in leads to the sign-in, a sign-in that git does not ask to `Errand::LetGitAsk`, and both in place to the push in the terminal, because neither window would change anything.
- `ade_git::asks_gh_who_you_are` reads `credential.helper` by the address (`--get-urlmatch`). The errand looks at the same thing from the home folder, so it closes when git asks `gh`, not before.
- `forge/server.rs` names the server of a repository. A domain too long for a button loses its beginning, never its end: the end says whose server it is.
- `Cockpit::way_in_to_a` answers Settings for `github.com` and `gitlab.com` only. A sign-in missing on another GitLab stays in the project that needs it.
- `is_untried` in `ade-acp/src/agents.toml` puts the line into the form; take it off after a live run.
- `without_a_mouse` walks a scene whose board is alive. When the place under the keyboard goes away with a lane that ended, Tab begins anew, and the walk took that for a full round. It now goes on until it finds a new place, and a failure says how many stops there were and how many went away.

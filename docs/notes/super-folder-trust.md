## Changelog

- A folder that came in an archive or from a shared disk can carry git settings that run a command of their own or send git through another server. Usta now reads those settings before it calls git, shows them and asks: "Trust this folder?" Until the answer nothing of it runs.
- Settings, Projects: "Trusted folders" with their number. It opens the list, and Forget makes Usta ask about a folder again.
- When an agent wants to commit a private file such as `.env`, the card now names the file.
- Copies of the session history from before an update are deleted after 30 days. When a session or a project is deleted, the older copies go at once, only the copy from before the last update stays for its 30 days.

## Progress

- **Trust in a folder** (`ade-git/src/trust.rs`). `git clone` brings no `.git/config`, an archive, a shared disk or a USB stick does.
  - What was proven before the change, by only looking at such a folder the way the window does (`strange_config.rs`, 22 kinds of settings, 22 readings, on Linux; the same calls by hand with git 2.52 on macOS): `filter.*.clean` and `filter.*.process` ran in `snapshot`, `changes`, `secrets_unkept` (gix) and `to_commit` (git); `core.fsmonitor` ran in eight readings, even in `ls-files` for the list of files, and in the watch itself. Both also from a submodule and from a linked worktree, the filter also from `config.worktree`, `include.path` and `includeIf "hasconfig:…"`. `core.sshCommand`, `credential.helper`, `core.askPass`, `remote.*.uploadpack`, an address `ext::` with `protocol.ext.allow`, `merge.*.driver`, `filter.*.smudge`, `gpg.program` and the hooks in `.git/hooks` did not run while the folder was looked at; by hand they ran at a fetch, a merge, a checkout or a commit. `diff.external`, `diff.*.command`, `diff.*.textconv`, `core.pager` and the editor never ran: every diff of Usta says `--no-ext-diff --no-textconv`.
  - One gate: `repo::open` and `run::Git::command` both ask `trust::allows` first, so no call of git and no reading by gix can pass by it. The config is read with the parser of gix, includes are followed whatever their condition says, submodules are found by the index. A config that cannot be read closes git as well; an index gix cannot read closes only the calls of git itself, because gix finds no submodule there either and the history stays readable. What was read is remembered by the stamps of the files, a second look costs a few `stat`.
  - **Never started instead of asked about**: `core.fsmonitor` is switched off by the environment (`ade_core::git_starts_nothing`) in every git Usta starts, also the two outside of `ade-git` (`brief.rs`, `gates/state.rs`). It reaches submodules too. The price: a big repository with the watcher of git is read without it.
  - **What counts as usual** (`trust/usual.rs`) and why: Git LFS and git-crypt, exact words and a program by its bare name or in a folder of installed programs, because the archive cannot put a program there; `core.hooksPath` inside the project (husky, lefthook, `.githooks`), because it can do no more than `.git/hooks`, which every program of git runs as well, and both run only when the person commits, pushes, merges or starts a session in a worktree; `ssh -i <key>` with harmless options; the usual keepers of passwords, `gh` and `glab`; `gpg` and 1Password; `merge.ours.driver = true`. Any sign of a shell (`;`, `$`, a new line) makes the line strange. `nbstripout` is asked about: `python -m` takes a module from the folder itself.
  - Also asked about, by the documentation of git and not tried: `core.gitProxy`, `core.alternateRefsCommand`, `gc.recentObjectsHook`, `hook.*.command` (git 2.52 does not know it yet), `gpg.*.defaultKeyCommand`, `remote.*.receivepack`, `remote.*.vcs`, `lfs.extension.*`, `lfs.customtransfer.*`.
  - **Settings that lead git to another server** are asked about too: `http.proxy`, `remote.*.proxy`, `http.curloptResolve` (tried by hand, git talked to the other server), and by the documentation `http.sslVerify = false`, `http.sslCAInfo`, `http.sslCAPath`, `http.proxySSLCAInfo` and `http.saveCookies`, each also for one address (`http.<url>.*`). Not asked about: `url.*.insteadOf` and the address of `origin`. They can name any server as well, but the keeper of passwords gives a key only to the server it belongs to.
  - The answer is kept in `trusted-folders.json` of the data folder: the folder of the repository and a SHA-256 of every line, never the line, which may hold a password. A new or changed line is asked about again, a line that went is not. One answer serves all worktrees.
  - While git is closed: `is_repository` and `has_commits` still answer, so nobody is offered to begin a new repository; secrets are looked for by walking through the folder; the night does not start an agent there.
- **Trusted folders in Settings** (`settings/trusted.rs`) stand under Projects, because Settings has no chapter about safety. Without a trusted folder there is no row. Forgetting needs no question: the next call of git asks again.
- **The card of a commit names the private file** (`Wish::private`). The name is looked for again when the card is made (`server/looks.rs`), only for a command with `git add` or `git commit`. Such a request cannot be allowed on Home, where the line would be missing.
- **Copies of the store** (`store/copies.rs`): older than 30 days go once a day (`Tidies`), all but the way back go together with a deleted session or project. The way back is the newest copy with an older schema.

- **`gh` and `glab` count as the net** (`guard/downloaded.rs`): `gh gist view … | sh`, `gh api … | bash`, `gh release download … && sh i.sh` ask like `curl … | sh`. What they say of this Mac (`completion`, `auth`, `config`, `alias`) stays quiet, so `eval "$(gh completion -s bash)"` does not ask.

## Known issues

- `gh release download` without a name, or with `*` in the pattern, saves files the guard cannot name, so running one of them later is not asked about. The same holds for `gh extension install`, `gh repo clone` and `git clone`.
- Hooks that came in the archive (`.git/hooks`, or `core.hooksPath` inside the project) are not asked about. They run at the first commit, push, merge or worktree, as in every other program of git.
- An agent and the person's own terminal call git themselves, with the folder's settings. For the agent Claude Code asks its own question first.
- The copy from before the last update still holds a deleted session for up to 30 days. The dialog says so.

## Design

- **A question about safety** (`dialogs::weigh`): title, one sentence, the exact commands on the inset ground (whole, an empty line between two, scrolled from 320 on), one quiet line with what follows. The keyboard stands on the safe answer, so Enter never says yes. "Trust the folder" is the one turquoise action, "Open without git" a word, Cancel at the end.
- Signs nobody can see and long gaps in such a command are shown: `⟨U+202E⟩`, `⟨␣×500⟩`.
- Changes of a folder whose git is closed hold the notice alone, at the top: no "No changes yet", which would not be true.

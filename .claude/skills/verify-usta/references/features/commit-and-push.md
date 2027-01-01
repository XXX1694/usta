# Commit, push, merge

One button at the foot of Changes is always the next step of the work: Commit, Push, Open PR, Merge or Get them. The road over it says how far it is.

## Sub-features

- `commit-quick`: the commit is named by itself, Enter commits. One that runs longer than three seconds has `Stop` over the button; a stopped commit changes nothing and keeps the message.
- `commit-described`: the name says what was done: the first sentence the agent said after its edits. Without such a sentence the task names the commit.
- `commit-seen`: takes the files as they were seen.
- `commit-request`: `Add the request` puts the whole request under the line, also a short one when the line says what was done.
- `commit-secret`: a private file stays out by itself.
- `commit-road`: Commit, Push, PR, Merged with one place for the next step.
- `push-server`: pushes, and gets the newer commits first when the server has them. A push that runs longer than three seconds has `Stop` too.
- `push-new-server`: sets up a server where there is none.
- `push-says-where`: says `Push to GitHub` when it goes there.
- `merge-worktree`: merges the worktree of a session into the project.
- `merge-conflict`: a conflict changes nothing; it leads to the files or to Claude.
- `git-in-words`: says in plain words why git stopped, with the next step.

## How to get to it (user POV)

- The button at the foot of Changes. `Commit`, `Push`, `Open PR`, `Merge` in the palette while they are possible.

## Driving it with the driver

One picture: `scripts/feature.sh commit-and-push`.

Preconditions:

- Scene `minute` near its end, or `road`. `saves` stands on a real folder, for files that are not saved: `scripts/shots/saves-commit.txt`. A push needs a server: use a bare repository beside the project.

Steps:

- **Commit.** Play `scripts/shots/minute-6-over.txt`. The files go down into the commit and the button says `Committed`.
- **Road.** Open scene `road`. `id:changes-road` marks the step the work stands at.

## Gotchas

- The line of a commit comes from the first of three that has one: the local model when it is switched on ([local-model](local-model.md)), the agent's own words, the task. It always stands in the field as a suggestion, and what the person writes there goes instead. Nothing is sent to an agent for it.
- The agent's words are the last thing it said after the last edit of a turn. The turn is the first one since the last commit whose edited files are still among the files of this commit: a turn whose edits were undone names nothing, and a later turn does not rename the commit. `Add the request` puts the request of that same turn under the line. When no edit of any turn is in the commit, because the files were changed by hand or by a command, no sentence is taken and the task of the first turn that edited names it, else that of the last turn.
- Of that answer the first sentence that tells something is taken, in the language it was written in: a question, a line that ends with a colon, a heading, a table, a block of code, a greeting and a lone `Done.` or `Готово.` are passed over, the marks of a list, of bold and of code are left out, and a long one is cut between words at 72 letters. A word like `Done` before a comma or a dash is dropped and the rest keeps its small first letter.
- The task names the commit when the agent said nothing after its last edit, ended with a question, or the files were changed by hand, and when that sentence holds a key, an address or a path. The path or the name of a file that this very commit changes may stand in it; any other path, and a name with two dots such as `vite.config.ts` of another place, may not.
- The name is asked for when neither the agent's words nor the task can name it: the task holds a key, an address or a path and there is no sentence to take, or two sessions worked in the folder.
- A hook of the project may refuse a commit. Its words stand in the note and the message is kept.
- `Stop` (`id:changes-stop`) comes only while a commit or a push has run for three seconds: a hook that sleeps shows it. Nobody stops a merge or a discard by hand. Without `Stop` a commit still ends after ten minutes and a push after two.
- `.ade/config.toml` written by Usta stays out of the commit of a task; `Add` takes it along.

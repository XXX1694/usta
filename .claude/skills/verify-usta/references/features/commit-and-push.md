# Commit, push, merge

One button at the foot of Changes is always the next step of the work: Commit, Push, Open PR, Merge or Get them. The road over it says how far it is.

## Sub-features

- `commit-quick`: the commit is named after the task, Enter commits. One that runs longer than three seconds has `Stop` over the button; a stopped commit changes nothing and keeps the message.
- `commit-seen`: takes the files as they were seen.
- `commit-request`: `Add the request` puts the whole message under the line.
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

One picture: `scripts/play.sh feature commit-and-push`.

Preconditions:

- Scene `minute` near its end, or `road`. `saves` stands on a real folder, for files that are not saved: `scripts/shots/saves-commit.txt`. A push needs a server: use a bare repository beside the project.

Steps:

- **Commit.** Play `scripts/shots/minute-6-over.txt`. The files go down into the commit and the button says `Committed`.
- **Road.** Open scene `road`. `id:changes-road` marks the step the work stands at.

## Gotchas

- The name is asked for when the task holds a key, an address or a path, or when two sessions worked in the folder.
- A hook of the project may refuse a commit. Its words stand in the note and the message is kept.
- `Stop` (`id:changes-stop`) comes only while a commit or a push has run for three seconds: a hook that sleeps shows it. Nobody stops a merge or a discard by hand. Without `Stop` a commit still ends after ten minutes and a push after two.
- `.ade/config.toml` written by Usta stays out of the commit of a task; `Add` takes it along.

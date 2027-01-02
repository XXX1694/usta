# Commit, push, merge

One button at the foot of Changes is always the next step of the work: Commit, Push, Open PR, Merge or Get them. The road over it says how far it is.

## Sub-features

- `commit-quick`: the commit is named by itself, Enter commits. One that runs longer than three seconds has `Stop` over the button; a stopped commit changes nothing and keeps the message.
- `commit-described`: the name says what was done: the first sentence the agent said after its edits. What it answers to a refusal or to an answer of yours is no such sentence. Without one the task names the commit.
- `commit-seen`: takes the files as they were seen.
- `commit-request`: `Add what I asked` puts the whole request under the line, also a short one when the line says what was done.
- `commit-secret`: a private file stays out by itself.
- `commit-road`: Commit, Push, PR, Merge with one place for the next step; the last stop reads Merged once the pull request is merged, and the ring stays on PR until then.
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

- The line of a commit comes from the first of three that has one: the local model when it is switched on ([local-model](local-model.md)), the agent's own words, the task. It always stands in the field as a suggestion, and what the person writes there goes instead. Nothing is sent to an agent for it.
- The agent's words are the last thing it said after the last edit of a turn. The turn is the first one since the last commit whose edited files are still among the files of this commit: a turn whose edits were undone names nothing, and a later turn does not rename the commit. A file is known by its whole path from the folder of the work: a file of the same name in another folder, in another checkout or outside the folder is another file. `Add what I asked` puts the request of that same turn under the line. When no edit of any turn is in the commit, because the files were changed by hand or by a command, no sentence is taken and the task of the first turn that edited names it, else that of the last turn.
- What the agent says after a refused request or an answered question, with no edit since, is its reply to the person and never the name: the last thing it said between its last edit and that answer is taken, and when that tells nothing either the field stays empty, because the task may name what was just refused.
- Of that answer the first sentence that tells something is taken, in the language it was written in: a question, a line that ends with a colon, a heading, a table, a block of code, a greeting and a lone `Done.` or `Готово.` are passed over, the marks of a list, of bold and of code are left out, and a long one is cut between words at 72 letters. A word like `Done` before a comma or a dash is dropped and the rest keeps its small first letter. A full stop does not end the sentence after `e.g.`, `i.e.`, `vs.`, `напр.`, `т. е.`, nor after `No.` before a number; after `etc.`, `и т. д.`, `и т. п.`, `т.б.` it ends it only before a capital letter.
- The task names the commit instead of that sentence when the agent said nothing after its last edit or ended with a question, and when the sentence:
  - says what the agent means to do or offers (`I'll now run the tests`, `Let me know if`, `Сейчас запущу`, `Дайте знать`, in Kazakh a last word on `-мын`, `-мін`, `-йын`, `-йін` or `хабарлаңыз`). An offer opens with `If you want`, `If you'd like`, `If you need`: `If you open the cart, each item is counted once` describes. After `Буду краток:` the rest is taken. A failure (`I could not fix the total`) still describes: it is true of the commit, the task would not be;
  - begins with `#` or with `fixup!`, `squash!`, `amend!`, which git reads as its own;
  - may hold what the agent read and the person never typed. A commit is pushed and cannot be taken back, and the task costs only a description, so the rule refuses when in doubt: a key, an address or a path; a word that mixes letters and digits (`Passw0rd1`, and with it `utf8`, `HTTP2`, `i18n`, which no rule can tell from a password); a word with one of `! # $ % ^ & ~ ?` inside (`Zima!Leto`); six or more digits in all; two parts joined by a colon (`admin:admin`, and with it `12:30`); three or more groups of one length joined by hyphens (`ABCDE-FGHIJ-KLMNO`); a word about signing in or a secret in English, Russian or Kazakh (`password`, `passkey`, `secret`, `token`, `key`, `otp`, `mnemonic`, `credentials`, `creds`, `auth`, `login`, `username`, `sign in`, `log in`; `пароль`, `ключ`, `токен`, `секрет`, `логин`, `войти`, `авторизация`, `учётная запись`; `құпиясөз`, `кілт`).
- What may stand in the sentence all the same: a number alone (`Step 2`, `12 tests`, `#12` inside the line), a version (`v1.2`), a name of the code like `Cart::total`, a word that only looks alike (`passed`, `author`, `входит`), the bare words `pass` and `вход`, which mostly mean something else (`the tests pass`, `на входе в функцию`), and the path or the name of a file that this very commit changes (`cart2.js`). Any other path, and a name with two dots such as `vite.config.ts` of another place, may not.
- The name is asked for when neither the agent's words nor the task can name it: the task holds a key, an address or a path and there is no sentence to take, or two sessions worked in the folder.
- A hook of the project may refuse a commit. Its words stand in the note and the message is kept.
- `Stop` (`id:changes-stop`) comes only while a commit or a push has run for three seconds: a hook that sleeps shows it. Nobody stops a merge or a discard by hand. Without `Stop` a commit still ends after ten minutes and a push after two.
- `.ade/config.toml` written by Usta stays out of the commit of a task; `Add` takes it along.

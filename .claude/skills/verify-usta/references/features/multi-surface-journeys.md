# Multi-surface journeys

Ways that cross several features. Read the files they name first. The preconditions of [the feature map](README.md) hold here too.

## From a task to a merge

[new-session](new-session.md), [cards](cards.md), [checks](checks.md), [changes](changes.md), [commit-and-push](commit-and-push.md), [pull-requests](pull-requests.md).

- Write a task, answer one question, let the checks pass, commit, push, open the pull request, merge it, put the session away. At every step one button leads and the road names the place.
- Demo: `scripts/shots/minute-1-start.txt` to `minute-6-over.txt`, then the scenes `pr-form`, `pr-failed`, `pr-green`, `pr-merged`.
- With a pretended server: `cargo test -p ade-ui --features driver --test all pr_whole_way::`.

## A night without the window

[queue](queue.md), [quitting](quitting.md), [troubles](troubles.md), [morning](morning.md).

- Put three tasks into the queue, close Usta and leave them working, kill the window, open it again. The ladder tells the truth about each task, and nothing ran twice.
- Demo: `scripts/shots/task-form.txt`, `quit-works.txt`, `morning-open.txt`.
- With a pretended Claude Code: `cargo test -p ade-host --test all night::` and `cargo test -p ade-ui --features driver --test all far_queue::`.

## One word in five places

[session-list](session-list.md), [home](home.md), [proof](proof.md), [status-bar](status-bar.md), [changes](changes.md).

- After the tests have passed the list of projects, Home, the chat, the bar and Changes say the same. Change one file by hand: all five stop saying it in the same moment.
- `cargo test -p ade-ui --lib one_word`.

## Two sessions in one project

[two-sessions](two-sessions.md), [collisions](collisions.md), [worktrees](worktrees.md), [run-the-app](run-the-app.md).

- Two sessions work in worktrees of their own. Each has its page, its port, its draft and its terminal. What is typed beside one never reaches the other.
- When both change the same lines Home says so, and it goes when one takes its change back.
- Demo: scene `collide`, then `scripts/shots/collide-open.txt`.

## What comes back after a restart

[window-frame](window-frame.md), [message-box](message-box.md), [editor](editor.md), [session-list](session-list.md), [history-and-log](history-and-log.md).

- Leave a draft, a queued message, an unsaved file, two chats side by side and a folded column. Start again on the same `--data`. All of it stands where it stood.
- The same after `kill -9` of a program that was started for this run, by its number.

## Without a mouse

[shortcuts](shortcuts.md) and every other file.

- Walk each scene with `tab` and the arrows. Every control is reached and has a name, and the ring never stays on something that is gone.
- `cargo test -p ade-ui --features driver --test all without_a_mouse::`.

## A release without what is not ready

- Nothing behind a door is seen in the window, the palette, the menus, Settings or the scenes.
- `cargo test -p ade-ui --features driver --test all closed::` and `cargo test -p ade-ui --lib closed::`.

## What stays manual

- A logout of macOS, the Dock, a file dialog, a drag from another app, notifications and sounds.
- A sign-in to Claude, GitHub, GitLab, Linear, Jira, Sentry or Gemini.
- A phone in the hand, a second Mac, VoiceOver.

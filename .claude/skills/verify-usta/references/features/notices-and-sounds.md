# Notifications and sounds

Usta calls the person when a session needs them, is ready or has stopped, and only when they look elsewhere.

## Sub-features

- `note-system`: a notification of macOS, and the icon in the Dock jumps.
- `note-sounds`: four quiet sounds, one for everything that comes at once.
- `note-silent`: silent about what is being looked at.
- `note-toasts`: short notes in the window; a problem stays, news goes. On Home a note stands above the command island, elsewhere at the top.
- `note-counter`: the number of who waits stands at the head of the window and leads there.

## How to get to it (user POV)

- `Settings` > `System` > `Notifications` and `Sounds`, with `Listen` for each sound.

## Driving it with the driver

No picture: the driver plays no sound and posts no notification.

Preconditions:

- A real window. The driver plays no sound and posts no notification.

Steps:

- **Closest path.** `cargo test -p ade-ui --features driver --test all sounds::`.

## Gotchas

- macOS may block the notifications of an app. The icon in the Dock jumps all the same.
- How the sounds are to the ear nobody can prove but a person.

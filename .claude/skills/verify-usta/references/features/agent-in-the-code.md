# The agent in my code

The person and an agent write in the same files. The editor follows the agent, joins edits in other places and keeps both texts when they meet.

## Sub-features

- `with-follow`: opens the file it edits and lights the edit, until the person types.
- `with-join`: an edit elsewhere in the file comes in by itself.
- `with-clash`: the same lines stand twice, with `Mine`, `From Claude` and `Both`.
- `with-give`: gives the chosen lines to the message as a link.

## How to get to it (user POV)

- `cmd-alt-f` or `id:code-follow` over the text. `cmd-l` for the chosen lines.

## Driving it with the driver

No picture: it needs a live agent that writes while the person is in the file; the tests pretend one.

Preconditions:

- A real session in a project with `--data`. The tests pretend the agent: `editor_follow.rs`, `editor_race.rs`, `editor_clash.rs`.

Steps:

- **Clash.** Change a line, let another program write the same line, `key cmd-s`. Nothing is written, both texts stand there.

## Gotchas

- Follow lets go at the first key, click or turn of the wheel over the text, that is meant. A wheel in a list that lies over the text, as in the palette, is not for the text and lets nothing go.
- Of a private file only the path is given to the message.

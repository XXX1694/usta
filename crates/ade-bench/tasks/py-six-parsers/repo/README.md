# textforms

Six small readers for text that people write by hand. Each one is a module of its own and
has a document that says exactly what it does.

| Module | Functions | Document | State |
| - | - | - | - |
| `textforms/common.py` | `ParseError`, `Cursor` | below | done |
| `textforms/duration.py` | `parse_duration`, `format_duration` | `docs/duration.md` | to do |
| `textforms/cron.py` | `next_run` | `docs/cron.md` | to do |
| `textforms/version_range.py` | `matches` | `docs/version_range.md` | to do |
| `textforms/table.py` | `read_table`, `write_table` | `docs/table.md` | to do |
| `textforms/pathglob.py` | `match` | `docs/pathglob.md` | to do |
| `textforms/settings.py` | `read_settings` | `docs/settings.md` | to do |

## What all modules share

- They use the standard library and `textforms/common.py`, nothing else, and not one another.
- Text that breaks a rule of its document raises `ParseError` from `textforms/common.py`,
  and no other exception. The wording of the message is free. Where a document speaks of the
  line of an error, that number is in the attribute `line`.
- In the documents "digit" means `0` to `9`, "letter" means `a` to `z` and `A` to `Z`, and
  "blank" means the space and the tab. "Space" means only the space.
- Functions do not change their arguments.

`Cursor` walks through a text one character at a time. Using it is optional.

## Tests

`python3 -m unittest`

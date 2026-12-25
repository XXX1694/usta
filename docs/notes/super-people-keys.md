## Changelog

- Your own shortcuts: click the keys of a command in Settings, or press Enter on them, and press the new ones. A key that belongs to another command moves only after you say so. The menu bar, the palette and the tooltips show what you chose.
- ⌘⇧], ⌘⇧[ and ⌃⇧` work on a real keyboard: macOS reports them as ⌘}, ⌘{ and ⌃~, and Usta now knows both spellings.

## Progress

- L-14, own keys. `shortcuts::Layout` is the one place that knows which key belongs to which command: the usual keys (`usual_bindings`) and what a person chose (`Prefs::keys`, only the differences, by the name of the action without `usta::`). `shortcuts::bind_keys` puts the bindings of the kit back first and its own after them, so a change needs no restart.
- A chosen key beats a usual one. A command that lost its key to another one is not written into `settings.json`: it has the key again as soon as the other one gives it back, and a new default of a later Usta never takes a key a person has chosen.
- The first binding of an action is what the menu bar and the palette show, the last one is what a tooltip of the kit shows. `Layout::bindings` therefore binds the first key twice.
- A binding with a context (the editor's `ON_THE_PAGE`) is no command of the list: it is bound last and stays as it is.

## Design

- Settings → Shortcuts is one column with a search by name and by keys. The keys of a row are its button, the whole list is one Tab stop with ↑ ↓ inside. While it records, the ring stands around "Press new keys. Esc cancels, ⌫ removes."; Tab leaves. A changed row has a small dot and "Usual" under the pointer or the keyboard.
- Refused with one sentence and no colour: a bare letter, what macOS keeps, what text fields need, whatever a terminal takes (⌥ with anything, ⌃ with anything but Tab, `` ` ``, 0, 1 and 9), ⌘⏎ and ⌘2 … ⌘9.
- The command that lost its key is lit for a second and fades. Reduce motion: no light.
- The main window never leaves the keyboard on what is gone: when the element that held it leaves (⌘, from a chat), the page takes it (`Shell::keeps_the_keyboard`), and Tab goes on from there. The panel in a window of its own did this already.

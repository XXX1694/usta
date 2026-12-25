## Changelog

- **Point at it.** Point in Preview, or ⌘⇧S: the element under the pointer is framed on the iPhone, the Android phone, the page and the demo phone, a click puts it into your message as a small picture with its name. Write "larger" beside it and send. What stands in a password field never goes along, neither as text nor in the picture.

## Progress

- `ade_devices::Sketch` is the screen for a person who points: flat parts with their place as shares of the picture, made from the tree of iOS and Android and, for a page, from the accessibility tree and one `DOMSnapshot.captureSnapshot`. It has no field for a value, so what is typed cannot get in. A field is private by its kind (`secret`, `type=password`, `autocomplete`) or by its name (`names_a_password`, one list for the tools and for pointing).
- `Sketch::shot` cuts the part out of the live picture (`Picture::cut`, only its own rows are read) and paints over every private field that lies in the cut.
- What goes to the agent are two files in `given/<session>/`: `element-….txt` (role, name, what it is inside of and beside, identifier or selector, place, device and ref for the tools of usta) and the picture beside it. `enclosed` writes both for the one picture and shows only the picture again, so a chip is one thing everywhere.
- Reading for a person does not count as reading by the agent: `Device::sketch` goes past `Common::looks`, so no session is told to read again.
- Live proof: branch `live/point` runs `pointing_live` on a page in Chrome, in Safari of a simulator and in the browser of an emulator.

## Design

| Need | Use |
| - | - |
| Point at an element | `glass::Pointing`, an overlay entity above the cursors, asleep until Point or ⌘⇧S. The element under the pointer keeps its light and everything around it is dimmed (`pointing::AROUND` of the scrim); the frame is the white of the person's finger, 2 px, 3 px outside, and glides to the next element on the one curve. A chip of popover ground says the name bright and the kind quiet, below the element, else above it. A button is meant as a whole, not the icon inside it; ↑ goes out, ↓ in, ← → along, Enter gives, Esc leaves. The line under the screen says "Click what you mean, Esc leaves" and Cancel, its height does not change. The wheel still scrolls the device, touches and keys do not reach it. When the picture changes the frame goes and the screen is read again |
| A pointed element in the message | the tile of the shelf: the cut picture, the name, "Button · Harbor phone". In the feed the same as a small tile |

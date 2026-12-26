## Changelog

### Fixed
- Pointing at an element: only the element under the pointer stays light, everything around it is dimmed. In the lower half of a screen a whole block above it used to stay light too.
- Pointing: the name of an element is always whole beside a small phone; what it is gives way first.
- "Warn both" writes its note in the language of the window, and shorter.

## Design

- The chip of a pointed element begins where the element begins. It stays inside the picture when it fits there and goes past the edge of a small phone when it does not; it never leaves the panel, and the kind is cut before the name.
- A hole in a dimmed picture is four masked fills of the whole picture (`pointing/face.rs`), never one quad with uneven borders: the shader picks the border by the quarter of the quad.

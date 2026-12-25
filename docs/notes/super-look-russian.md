## Changelog

- Usta speaks Russian. Settings, Look, Language: as in macOS, English or Русский. It changes at once, without a restart. Claude Code and your programs keep the language they speak.

## Progress

- `tongue::Spoken` is the global that tells a change of tongue. A field that is born with a hint is made by `tongue::field`, it follows by itself. The cockpit tells Team anew from the chat (`Teams::says_it_anew`), closes git notes that only tell and says the faults again.
- A step of a team that the chat has already let go keeps the tongue it was told in until the next start.
- The privacy questions of macOS (`NS…UsageDescription`) are English in every tongue, they need `ru.lproj/InfoPlist.strings` in the bundle.

## Design

- Settings, Look: a row "Language" under "Text size", the names of tongues are in their own tongue.

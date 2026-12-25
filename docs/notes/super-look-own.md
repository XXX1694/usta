## Changelog

- Settings, Look, Accent: the colour of the agent and of the main button. Eight to choose from, each reads in every theme.

## Progress

- `look/shade.rs` counts in OKLCH and moves an ink away from its ground until it reads. `look/pairs.rs` holds the least contrasts, the tests read the same numbers. `look/accent.rs` dyes a look with an accent. A colour closer than 25° to amber or red is refused, it means something else.

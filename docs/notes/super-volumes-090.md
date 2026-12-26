## Changelog

### Fixed

- "Find when it broke" clears after itself in Docker only what the search made. A volume with a name of its own in the compose file is the one your project uses, and it is never removed; the offer names it before the search, next to the database.
- ⌘K offers a new file only for a name with a dot or a slash. A word that is nowhere finds nothing, and Enter makes no empty file of it.

## Progress

- `broke/ground/clears.sh` takes away what carries the label `com.docker.compose.project=<name of the copy>`: containers with their nameless volumes, then networks and images by `down` without `--volumes`, then the volumes with the label. No name comes from the compose file.
- `Docker::volumes_met_in` asks `docker compose -p usta-apart config`: a volume whose name does not carry that project is shared with the project of the person, `external` ones too. They are told with the words and in the place of a base of `.env`. Without Docker or with a file that cannot be read nothing is said, and the check cannot bring such a volume up either.
- Nobody else in Usta removes a volume: worktrees, own databases and the stand of the pictures never call `down`, `volume rm` or `prune`. An own database goes by `dropdb` of the name Usta gave it.
- The live test `broke_live` stands behind `#[ignore]` and runs on a branch `live/<name>`.

## Known issues

- When the last place that was checked has no compose file at its root, containers a check started there stay, as before.

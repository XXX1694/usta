# The daily walk over the map

The workflow `map` compares the map with what changed in `beta` once a day (`scripts/map-walk.sh`) and goes red when they disagree. A red walk is one task for one agent: one repair, one pull request. This file is the handoff that [overnight-usta](../../overnight-usta/SKILL.md) asks for.

## Handoff

- **Goal.** The first row of the table that disagrees agrees again.
- **Done means.** In the worktree `scripts/map-walk.sh --only <feature>` ends with 0 and `cargo test -p ade-core --test all feature_map::` is green.
- **Isolation.** A fresh worktree under `.claude/worktrees/` from `origin/beta`, on the branch `super/map-<feature>`.
- **Permissions.** Commit, push that branch, open one pull request into `beta`. Never merge. Never a second row in the same pull request.
- **Stop hatch.** After two honest tries stop, leave the tree clean and say what was found: in the pull request as a draft, or in the reply when there is nothing to commit.

## Steps

1. Find the table. `gh run list --workflow map --branch beta --limit 1 --json databaseId,conclusion` names the last walk. Green, or a pull request `super/map-*` is already open: there is nothing to do, stop. Red: `gh run download <id> --name map-walk --dir target/map-walk-red` and read `table.md` there. On a Mac the walk also runs here: `scripts/map-walk.sh <commit of the last green walk>`.
2. Take one disagreement: a line under `The map as a whole` first, else the first row whose last cell is not empty.
3. Read the code of that feature from [sources.md](sources.md) and decide who is wrong.
   - The map is wrong (an id that was renamed, a step that moved, a word that changed, a test that was renamed): correct the file of the feature, its recipe in `scripts/shots/` or its row in `sources.md`.
   - The app is wrong (the test that holds a sub-feature fails, a recipe stopped working and nobody meant it): follow `fix-usta`, with a test that fails before the fix.
   - Nobody can tell from the code: say so and stop. Never weaken a recipe or a test to make the walk pass.
4. Prove it. `scripts/map-walk.sh --only <feature>` ends with 0. Open the picture it names with Read and compare it with what the file of the feature says.
5. One pull request: the row before, the row after, the picture, and the sentence of the map that changed or the cause of the fault.

## What the walk does not see

It proves that a recipe still plays and that the named tests are green. Whether every sentence of a touched feature is still true is read by an agent: a row that agrees and whose file of the map is `as it was` while its code changed is the place to look, after the red rows are gone.

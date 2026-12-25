## Changelog
- A resting session stands where its pull request puts it: a failed check or asked changes under Needs you, running checks under Working, a green one under Ready for review.
- A failed check of a commit is announced once.

## Progress
- `forge::PrMood` turns a PR into a section, a sign and a line; `CockpitState::section_of` asks the agent first and the PR only when the agent rests.
- `Change::PrNeedsYou` comes once for a head commit.

## Design
- `Sign::GoesThere` is a quiet dot: something works, but not here.

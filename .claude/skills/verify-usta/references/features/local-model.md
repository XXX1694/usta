# Small jobs on a local model

If Ollama runs on this Mac it can name sessions, draft commits and sum up what was done. Off until it is switched on.

## Sub-features

- `small-off`: off by default, nothing changes without it.
- `small-title`: a better title for a session.
- `small-commit`: a draft of a commit, which then comes before the agent's own words and before the task.
- `small-here`: only this Mac is called, a model that goes to a cloud is not offered.

## How to get to it (user POV)

- `Settings` > `Claude Code` > `Small jobs on a local model`.

## Driving it with the driver

One picture: `scripts/play.sh feature local-model`.

Preconditions:

- Ollama with one small model, or the pretended one of `crates/ade-small/tests/all/pretend.rs`.

Steps:

- **Switch.** `click id:settings-small`. `id:settings-small-told` says what was found on this Mac.

## Gotchas

- A text of a local model is signed `local model` where it is shown.
- On a low battery it rests.

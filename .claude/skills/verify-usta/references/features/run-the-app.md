# Run the project

One press starts the project with the command Usta knows, and Preview opens at the address the server names. Every worktree has a port of its own.

## Sub-features

- `run-start`: starts and stops the dev command.
- `run-offered`: offers the command it knows, one press approves exactly that.
- `run-approve`: a command that came with the project waits for a yes.
- `run-ports`: every worktree has its own port and page.
- `run-why-ended`: says why the app ended: a taken port, a missing package.
- `run-on-a-device`: Run goes to the device chosen in Preview: `flutter run -d`, `gradlew installDebug` and a start by adb, or `xcodebuild` and `devicectl`.
- `run-reload`: `Hot reload` and `Hot restart` stand under the strip while `flutter run` goes; a reload on save is off until it is chosen in the menu of the device.
- `run-signing`: a build that Xcode did not sign, a locked iPhone or a developer it does not trust is said in plain words with the next step.
- `run-setup`: the setup command of a fresh copy.

## How to get to it (user POV)

- `cmd-r` and `cmd-.`, the sign of play in the head of the session, `Run` in Preview.
- The commands stand on the page of the project, tab `Run`: `Setup`, `Run command` and `Preview address`, an empty field showing an example. The button in the head of the page is `Run`.

## Driving it with the driver

One picture: `scripts/play.sh feature run-the-app`.

Preconditions:

- Scene `preview`. A real run needs `--data` and a project with a dev command.

Steps:

- **Run.** `click id:preview-run`. The button becomes `Stop` and `id:preview-port` names the address.

## Gotchas

- The run goes in a terminal of its own. Its output stands in the tab `Terminal`.
- A port that somebody else holds is left to him and named.

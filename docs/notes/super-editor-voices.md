## Progress

- 2026-12-25. The editor speaks with language servers, behind the door of the code (`editor::tongue`). A server runs code of the project, so it starts by itself only where the checks were approved; elsewhere a line asks once, and the answer is kept in `desk.json`.
- Mistakes go with the text while the server thinks. F8 walks through them when there is nothing to settle, the words of the one at the cursor stand at the end of its line and move nothing.
- What agents change on the disk is told to the servers from the state of git.
- F12 and a click with ⌘ go to the definition, resting on a word shows what the server says of it.

## Design

- At the right end of the path: «Reading the project…» or «2 errors», nothing else.
- Lines above the text: «Hints run the code of this project: gopls. Start · Not here», «gopls stopped 3 times. Start again · Copy its journal», «No gopls on this Mac: no hints, no errors. Copy the command · Don't show». Usta installs nothing.

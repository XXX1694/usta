## Changelog

- **Before and after.** When an agent has played a saved scenario, the end of its turn says how many screens look different. A click opens the pair in the body of its device with a curtain between them; the places that changed are framed, for iPhone, Android and the page apart. "As it should be" makes the new look the one the next run is compared with, "Fix it" puts both pictures into your message. The clock, whatever moves by itself and password fields are left out.

## Progress

- `ade_board::looks`: `calm` takes a step's picture once three looks agree and remembers what moved between them; `changed` finds the places (cells of about 1 % of the short side, joined within two cells, then to the pixel); `pairs` and `accept` keep what the person accepted in `looks/<project>/<scenario>/<device and variant>/`. Two pictures are a pair only with the same size and mood (theme, text size and language as the device says, `Device::mood`).
- Everything a turn has played is one `Comparison`: a second scenario adds to it, the same scenario on the same device replaces its own part. A look is named by run, lane and step (`LookAt`).
- A screen without a picture says why (`StepState::no_look`: never came to rest, a value that is never written down, the step did not pass, the run did not get there). The line then has no green mark and says "Compared 2 of 5 screens", or "3 without a picture" beside the changes; the hint names the screens.
- An accepted look remembers the branch it was accepted on. A branch is compared with its own look, a new branch begins from the last one accepted anywhere; eight branches are kept for a step.
- A run takes pictures only while `Part::Before` is open (`BoardView::keep_looks`): one for each screen, after the last check before the next act. It costs three screenshots and two pauses a screen.
- No picture is taken when a value that is never written down may be on the screen, or when the private fields cannot be read. Private fields are painted over before the file is written.
- Live proof: branch `live/before` plays one scenario ten times without a change and once with another button on a page, a simulator and an emulator (`looks_live`).

## Design

| Need | Use |
| - | - |
| Two looks of one screen | `glass::Curtain`: the pair in the flat body of its device, the earlier look left of a 2 px white hem, the later one right of it, a round grip of popover ground on the hem, "Before" and "After" as chips at the lower corners while there is room. The places are framed in the agent's turquoise, because it changed them. The curtain sweeps once from the right to the largest change on the one curve; ← → move it, Space turns the whole picture over, ↑ ↓ go to the next screen, Enter accepts |
| The looks of a turn | one line under the proof, "3 screens look different", with a chevron; it unfolds to the picture and the words beside it (under it for a page), with the platforms as a segmented choice. While it is open it has the one filled button, unless something is written in the message box |

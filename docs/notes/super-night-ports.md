## Changelog

- Two sessions of one web project can run at the same time: every worktree has a port of its own, and the preview shows the page of its own session.
- The preview says "Not running" when nothing runs in a worktree, instead of the page of another session, and "Starting…" while a server comes up.

## Progress

- 2026-12-25. **Every worktree has ten ports of its own** in 42000–48999 (`ade-git/src/ports.rs`, table `copy_ports`). The block is bound to the folder of the worktree and stays with it; a worktree that is gone gives it back at the next hand-out or cleaning.
  - The agent, Run and Setup of a worktree get `USTA_PORT`, `USTA_PORTS` and `PORT`. The project folder gets none of them, and a Usta started from a worktree does not hand its own on.
  - Before each Run the first port is asked on 127.0.0.1 and ::1. A server of the same session that was just stopped has 2 s to let go. If somebody else has the port, the worktree moves to the next free block, and the preview says so until the next run.
  - **The address of the preview:** what the server of this session said while it runs, else `run.preview` with the port of the worktree. An address on another host stays as it is. What an ended server had said is forgotten in a worktree, so nobody's page on 5173 shows there.
  - Vite, Astro and Angular do not read `PORT`. The suggested command tells them: `npm run dev -- --port ${USTA_PORT:-5173}`. A project that sets its own port, starts several programs, or a Mac whose shell is fish gets the command as before. Commands that were approved already are not touched.

## Design

- Preview of a worktree at rest: "Not running" / "This worktree has a page of its own, on port 42010." / Run. The project folder keeps "The app is not running".
- "Starting…", with the seconds after 3 s, for up to a minute while the server is silent. After that the address and "Open in browser", as before.
- The place of the page (`localhost:42010`) stands beside the command in the strip of a worktree. "Port 42010 is taken by another program, so the page is on 42020." is a quiet line under the strip, without a button.

## Known issues

- A server that neither reads `PORT` nor says its address is looked for on the port of the worktree and not found there. `$USTA_PORT` in the dev command helps.
- When the agent of a worktree has started the server itself and a person presses Run too, the port counts as taken and the second server gets the next block.
- Cookies on `localhost` do not know ports. The browser of the preview has a profile of its own for each start, a page opened in the person's browser shares them.

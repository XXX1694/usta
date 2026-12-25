## Progress

- 2026-12-25. **The window lends its tools (step 7 of N-01, third part).** Devices, previews and drawings need a window, the bridge that agents talk to is at the host. The window says `LendTools`, the host asks it with `ToolAsk` and gets `ToolAnswer`; with several windows the last one that came is asked. Without a window a call answers "The Usta window is closed", and a call that waited when the window went is answered the same.
- What a tool did (a step on a device, a drawing, a message) is told to the host as an event of the window; other rows are refused from a window.
- A host that cannot stand up: after three attempts a terminal that waits for it says why, and it is not started later behind the person's back.
- **What happens to the bridge of the host is told in the window.** The host sends `Falls` (frame 78) at the start and at every change, `Link::falls` hands it to `Cockpit::hears`: a socket that was taken away, an agent that is not heard, a time without checks are the same lines as before. A new host starts its count anew, which is not a new fall.

There is no program here. To get Usta, take the [latest version](https://github.com/XXX1694/usta/releases/latest).

These four files are how Usta counts the people who use it, and there is nothing else to it. On a day it is used, Usta downloads `day.txt` once, `week.txt` once a week, `month.txt` once a month and `first.txt` once ever. GitHub shows how often a file was downloaded.

- The request has no name, no ID and no version in it. GitHub sees the network address, as with any download. Usta has no server and never gets it.
- Only a signed release of Usta that a person opened asks for them. A build from the sources, a demo, a test, an agent and a robot do not, and `USTA_NOT_COUNTED=1` stops any other.
- Settings → Usta → Count me in the open counter switches it off, and then not one request is made.
- [The numbers](https://github.com/XXX1694/usta/tree/stats) are open to everybody.
- [The code that asks](https://github.com/XXX1694/usta/blob/beta/crates/ade-ui/src/release/count.rs) and [the code that draws](https://github.com/XXX1694/usta/tree/beta/scripts/usage).

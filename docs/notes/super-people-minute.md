## Changelog

- "See a demo" tells a story of one minute: the task is written, you press Start, two helpers work, a phone is walked through, a question waits for you on Home, the tests pass and you commit. Nothing in it fails, and nothing is answered for you.

## Progress

- R-04. `ade_core::minute` is the scene, `stage::begin` plays it, `--demo` without `--scene` opens it. A cue with `Move::Rests` waits for the person; the answer and the commit let it go on. `cockpit::Heard` is what a pretended agent hears: a message or a commit.
- No git of a pretended session is real: `Cockpit::pretends` takes every `GitAction` of it, so a demo never tells a fault about a folder that is not there.
- The endless feed (`DemoFeed`) is no longer played by the window; the tests of `ade-core` still use it as data.

## Design

- The strip of the demo has a line for every act and stays at the bottom of the window. After the commit it holds the one turquoise action, "Try it on your project", and the quiet "Watch again".
- The demo leads to the next place only while the person stands where it left them. The Terminal tab is not there in the demo.

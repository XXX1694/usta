# A new version comes by itself

## Changelog

### Added

- A new version of Usta comes by itself. It is loaded quietly and checked, and only then the feather shows: "Usta 0.9 is ready", Restart.
- Close Usta and open her again, and it is the new version already. It goes in only when nobody works then: agents that go on without the window, a schedule and what is not saved yet keep the old one for that time.
- Settings, Usta: "Download and install by itself". Switched off, everything goes by the button as before.

### Changed

- Later hides the feather until the next version. What is loaded still goes in when you quit.

## Progress

- 2026-12-26. **Loaded ahead** (`release/ahead.rs`). When a look finds a newer version, the copy can replace itself (`Way::Itself`) and the switch is on, the download begins without a word. The bar says nothing of the version until it is ready, or until the try has failed: then stands "Update" as before, without an error. The proofs are those of the button: hash, signature of the image and of the app, notarization, and once more before the exchange. Nothing of the last run is trusted: a start asks GitHub again, compares the hash of the image that lies there with the answer and unpacks it anew.
- **Once for a version.** What broke off goes on from its place with the next look (a start, or four hours). A file that is itself wrong (hash, signature, version, macOS, does not begin) is thrown away and not asked for again until another version is out (`release_refused` in the layout).
- **A dear network** (`release/network.rs`): `nw_path_monitor` of Network.framework, called through `block2`, which Usta has already. Expensive, constrained, without a way or without an answer in 3 s: nothing is loaded by itself, and what is under way stops there and goes on another time. Whoever presses Update is asked nothing.
- **It goes in at a quit** (`quit.rs`, `makes_room_for_the_new_one`): after everything was stored and every agent stopped, a helper waits for the end of Usta, proves the copy again, exchanges the two and opens nothing. ⌘Q, the red button and Quit in the Dock count; logging out, a restart and a shutdown of the Mac do not, there is no time for a proof.
- Quit in the Dock lets an idle host go now, as ⌘Q did. It stayed behind before, and with it nothing could be replaced.
- **The way back after a quit.** Nobody watches a start that comes hours later, so the new version looks after itself: with the lock in its hands and before any window it starts a helper that knows its number (`Errand::LooksAfter`). If it falls before it has lived 5 s with its history, the helper puts the old one back and opens it, and that version is not put in place by itself again. What cannot run at all is found earlier: the unpacked copy is started once with `--begins`, which ends at once and opens nothing. Every later version has to know this flag, a test in `launch.rs` holds it.
- **Closed and opened at once.** The exchange takes a second or two and holds the lock of the data. Who is opened in between waits for it, up to 15 s, instead of saying that Usta runs already, and then becomes the new version (`release/turn.rs`).
- **A start tidies first.** The copy of the last run beside the app goes before a new one is unpacked there, and a copy in the making is held, so that no other start clears it.
- `scripts/update-trial.py` speaks to the bar again and walks this way too: it comes by itself, a quit, a new one that is killed at its first start, closed and opened at once.

## Design

- A version that is ready says two things in its cell: "Usta 0.9 is ready" in the quiet ink, "Restart" in the bright one, one press for both. In a narrow bar the verb stays alone beside the feather.
- What Usta does by itself is not shown while it goes on. Who asks for it ("Look for a New Version") sees the download in the cell.

# The window is checked on Linux

## Progress
- A working branch `super/**` no longer waits for a Mac to test its window. `check.yml` builds the window and its tests once on Linux (`window-linux-built`), five machines run a share each (`window-linux-1` … `-5`), one checks the list of what only a Mac can tell (`window-linux-list`), and `window-linux` says the verdict of all. Release branches, `beta` and tags run everything on Macs as before; `scripts/green.sh` still asks for `lint`, `crates` and `window` of a Mac.
- 1,800 of the 1,830 tests of the window run there, from the push to the verdict in 6 minutes 3 seconds when the cache is there, in about 12 without it. The other 30 stand by name in `scripts/window-only-on-the-mac.txt`: what signs and wraps a release, pictures on the clipboard, fonts of macOS, ⌘ in a field and as it is written, parts of the terminal behind the host, quick copies of folders on APFS. A name there that is no test, or a test there that passes without a Mac, fails the list.
- What Linux never sees: `--smoke`, which opens a real window, Metal, the menu of macOS, code under `target_os = "macos"`. A change to those is proven by the release branch.
- The first whole run found a test that was red on the release branch itself: the walks without a mouse covered 24 scenes of 31.
- The cache of the build is written by `beta`, or by the first branch that finds none, without the crates of the workspace.
- The walks without a mouse are eight instead of four, and a share begins with its long tests: they stood at the end of the alphabet and everybody waited for them.

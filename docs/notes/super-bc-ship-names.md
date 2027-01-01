# super/bc-ship-names

This branch waits for the owner's word and is not to be merged as it stands. It holds `super/bc-ship` as it was at `2062e601c`: the names of the functions taken out of a release and kept beside it. The other work of that head (the cask for Homebrew, the pictures of the demo phone held once, the guard against a file held twice) goes into `beta` with `super/bc-ship` and is not the question here.

## What it does

- `scripts/release/names.sh` writes the names of the functions of `Usta` and `usta-host` into `Usta-names.txt.gz` and strips both programs before they are signed; `scripts/bundle-macos.sh` calls it.
- `scripts/release/upload.sh` puts the file beside the image of a new release, `scripts/release/finish.sh` takes it from the run of GitHub (the artifact `Usta-names` of `dmg.yml`), `scripts/release/image.sh` refuses an image whose programs still carry names.
- `scripts/release/named.sh <tag> <Usta or usta-host> <offset>…` reads an offset of a journal back into a name.

## What the owner decides

`docs/PROGRESS.md`, 2026-12-25: "A release build keeps the names of its functions (nothing strips them), so a panic in it names who called whom". This branch reverses that line.

- For it: `Usta.dmg` of 0.14.0 is 6.1 MB smaller to download (59.7 MB as published, 53.7 MB with the same programs stripped), and the two programs take 37.9 MB less in Applications.
- Against it: a panic in a person's own log keeps its thread, its place in the code and its words, and loses every name of Usta's own code; a crash report of macOS loses them too. The names come back only for who has the file of that release and `named.sh`.

## To repair before it could merge

From the review of 2027-01-01 (round 1 of `super/bc-ship`):

1. `named.sh` reads a number without `0x` as hex. A crash report of macOS gives the distance in decimal, so the script names a wrong function. A number without `0x` is refused or read as decimal, the usage says which, a test holds it.
2. `finish.sh` publishes a release without its names when the run holds none: one line to stderr, and the image goes out with stripped programs for good. It has to stop there, before anything is signed. The line of `upload.sh` after a failed upload should name the repair.
3. The guard of `upload.sh` that keeps the names away from a release that is out has no test: with `went_out=1` under `published=true` all tests stay green.
4. The line of `docs/PROGRESS.md` quoted above ends with this branch. Its notes have to say so, or the journal contradicts itself.

Also open: `CLAUDE.md` → Release names neither the file nor the script; `named.sh` gives the first byte of a function to the function before it, which is right for the journal and one off for the first frame of a report of macOS; the first run of `names.sh` and `strip` on GitHub's Mac has not happened.

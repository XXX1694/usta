# super/feather-path

## Changelog

- Usta updates itself. A new version is one row above Settings: Update downloads it, checks it and says Ready, Restart opens it in the place of the old one.
- Whatever goes wrong on the way is named in the row, with a button beside it, and the version you have stays whole.
- A restart never stops an agent without a question: When they finish, Restart now or Cancel.
- Later hides the row until the next version. Settings keep it.
- A copy without a signature of its developer says Install by hand: Usta downloads and checks the image, you drag the app.
- Check for Updates in the menu, Update Usta in the command palette.

## Progress

- The new crate `ade-release` holds the whole path without GPUI: the offer in the answer of GitHub, the download, the proofs, the copy beside the app, the exchange and the way back. `ade-ui/src/release/` shows it and asks.
- Only the tag, the size and the hash are taken from the answer. The address of the image is made by Usta, the redirects may only be https. An older or the same version is refused before the download, and once more by the `Info.plist` inside.
- The order: `curl` into a folder of Usta, SHA-256 against `assets[].digest`, the image read-only and not browsable, `ditto` into `.Usta.app.update` beside the app, then the proof of the COPY: `codesign --verify --strict --deep` with the requirement of team `PLMP6KGXR8` and `dev.usta.app`, and `=notarized`. Nothing out of the image runs before that. Right before the exchange the copy is proven again, with the code hash it had the first time, so a copy that was changed in between is not put in place.
- The old Usta starts itself once more with `--finish-update`, which waits for the old process to end, exchanges both folders in one step (`renamex_np`, `RENAME_SWAP`) and opens the new one. The old one is kept until the new one has opened its store. When she does not come, the folders are exchanged back and the old one says Did not start.
- A broken download goes on where it was.
- `release_opened` in the layout file became `release_later`: a click no longer hides a version nobody has installed.
- `scripts/update-trial.py` walks the real path with a real window (the driver, no picture on the screen): two builds of one program, an own web server, an own folder. It checks the download with its cancel, a damaged file, a broken connection, a folder without rights, a wrong signature, a new version that does not start, and the good one, and takes a picture of each state at three sizes. The workflow `update` runs it on GitHub when the path changes, signed by a certificate made for the run (`scripts/trial-certificate.sh`), in English and in Russian.
- Only a build with the driver can be told another web server or another signer (`USTA_DRIVER_UPDATES`, `USTA_DRIVER_TEAM`). A release build knows GitHub and the team of Usta, nothing else.
- What only a real install shows: the proof of Apple (`=notarized`) on a released image, `open -n` of an app in /Applications, and whether macOS asks about App Management.
- The host of the agents (`USTA_HOST=1`) is not known to the restart yet: a terminal that lives there is counted as one that stops.
- Known: a restart asks about agents that work or wait for an answer, because they live in the window until the host does.

## Design

- `Words::bright` is a new role of a button: the ground is the ink of the text, its words are the page. It is the one action of the update, so that neither turquoise nor amber speaks for it. `Weight::Bright` is the same in a dialog (`dialogs::propose`).
- The row is 52 high and 84 with the button on a storey of its own when the sidebar is narrower than 240 (`tokens/feather.rs`). An action that is not the main one (Cancel, Now, Details) is a quiet word.
- A reason is told in the tooltip and in the window of the version, never in a toast.
- The window of a version shows plain words from the release, without links or markup.

# Updates

A new version is loaded ahead, checked and put in place when Usta is closed or by one press. A version that does not start gives its place back.

## Sub-features

- `up-ahead`: loads a new version quietly and says so when it is ready.
- `up-quit`: goes in at a quit, when nobody works.
- `up-button`: the old way by a button. A failure it knows has its own words and its own button, the rest says `Did not work` and points to the log.
- `up-asks`: never stops an agent that works without a question. An agent that rests is named in the same question before the restart.
- `up-back`: goes back to the old version when the new one does not start. After a quit the new version is tried once more in its place, and one that does not begin there goes back at once, before anybody opens it. A new version that hangs, so that its window does nothing for three minutes of a Mac that is awake before it has stayed, is ended and the old one comes back. A new one that started stays also when the folder of the update is full, and nothing goes in place that could not be marked as new.
- `up-checks`: after the download the bar names each step: checking the file, opening the image, copying as `.Usta.app.update`, trying the new copy. Of the two known failures of the finisher, Usta that did not quit in time and another Usta that holds the data are told at the next start and do not keep the version from being tried again. An answer of GitHub that gives no file says `GitHub said no` and not that the connection broke off. While a new version is ready, its line and its question name the folder where its image lies. A quiet failure at a quit is shown as a failure with its own words, not only written in the log.
- `up-signed`: takes only what Usta has signed.
- `up-news`: shows once what is new, the three newest things with a film.
- `up-news-rest`: after an update over several versions `14 more changes` unfolds the others, each with its line and its version.
- `up-feathers`: a feather for every version.

## How to get to it (user POV)

- The feather at the version in the bar; without a bar, a door of its own beside the eagle of the strip. `Usta` > `Check for Updates…`, `Update Usta` in the palette.
- `Settings` > `Usta` > `Download and install by itself`.

## Driving it with the driver

One picture: `scripts/play.sh feature updates`.

Preconditions:

- Only a build with the driver can be told another web server: `USTA_DRIVER_UPDATES`. The whole way is `scripts/update-trial.py`.

Steps:

- **Offered.** Start with `USTA_DRIVER_RELEASE=<newer tag>`. The bar shows a feather in `id:bar-version`.

## Gotchas

- Nothing is loaded by itself on an expensive or constrained network, nor by a copy that cannot replace itself.
- Never let a run update the installed Usta of a person.
- No script plays a window that really hangs or a disk that is really full. A new version that hangs is a stand-in that sleeps for ever in `ade-release/tests/all/hangs.rs`; the full disk is a small image of `hdiutil` that an image of an update fills, in `ade-release/src/note.rs`. Both run on a Mac only and open no window.

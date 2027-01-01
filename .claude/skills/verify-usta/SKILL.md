---
name: verify-usta
description: "Drive the real window of Usta without putting it on the screen: one command that plays a scene, a feature or a list of orders and answers with a picture or a film, and the map of every feature. Use to prove a change of the app, to reproduce a report, or to look over a whole build."
disable-model-invocation: true
---

# Verify Usta

Usta has a driver. A debug build plays orders in a window that nobody sees and takes pictures of it. The mouse, the keyboard and the foreground of the person stay theirs. One command does all of it and answers with the path of the picture:

```sh
scripts/play.sh scene home
scripts/play.sh scene chat 'key cmd-,' 'wait 1000' --size 1000x700 --tongue ru
scripts/play.sh feature settings
scripts/play.sh steps scripts/shots/asks.txt
scripts/play.sh scene asking next 'wait 1200' --film
scripts/play.sh list
```

It lets cargo build Usta with the driver (a second when nothing changed; `--as-it-is` plays the program that is there), opens it in a home, a store and a temporary folder of its own, plays, and removes them. The picture is under `target/shots`, or where `--out` says, and what every order answered stands beside it as `<picture>.log`. Open the picture with Read and look before you claim anything. `scripts/play.sh scene --help` names every option.

Read the file of the feature in [references/features](references/features/README.md) before driving. It says how a person gets there, which scene shows it and what goes wrong.

## What it plays

- `scene <name> [order]...`: one still state of the demo with invented projects, then the orders. `list` names the scenes.
- `feature <name or number>`: the scenario of that feature in the map, `scripts/shots/map/<name>.txt`.
- `steps <file>`, or `steps -` for the standard input: a file of orders whose head says where it plays. `# scene <name>` is a scene, `# ground shop` a real project that `scripts/shots/ground/shop.sh` makes for the run. `# env USTA_NAME=value`, `# tips`, `# points`, `# first <name>` and `# prefs <json>` are used as the files of `scripts/shots/` use them.
- Many at once, in several sizes, tongues and looks: `SCENES="home chat" SIZES="1440x900" TONGUES="en" LOOKS="black" scripts/shots.sh target/debug/ade-ui <folder>`.

## Orders

- `key`, `click`, `move`, `type`, `scroll`, `drag`, `down`, `up`, `resize`, `find`, `windows`, `target` come from the driver of GPUI Kit. Each order answers with one line, and `find`, `windows` and `target` are asked for their answer: read it in `<picture>.log`, which is there after every play.
- `wait <ms>` moves the clock of the script, `rest <ms>` the one on the wall, `next` plays one step of a scene, `repeat <n> <order>`, `carry <x> <y> <file>` and `carry drop` bring files.
- `record start <file.mp4>` and `record stop` make a film, `--film` records all the orders. `@OUT@` in an order is the path of the picture without `.png`.
- `scripts/films.sh <program> <folder>` plays `scripts/shots/film-night-*.txt`, `film-preview.txt` and `film-merge.txt` in English, Russian and Kazakh and joins the parts of a film: the films of `promo/catalogue`. `scripts/themes.sh` takes the pictures of `themes`.
- A word for the stage goes with `--set` or `# env`: `USTA_TEXT`, `USTA_DENSITY`, `USTA_MOTION`, `USTA_STAGE_SERVICES`, `USTA_STAGE_WEEK=asks` (nobody of the scene works or waits and the first start lies a month back, for the card of the week), `USTA_CROWD=<n>` (n more sessions in the scene, for a crowded strip); for the glass `USTA_DESK` (`white`, `black`, `picture`: what is painted behind the window, since a picture never has the blur of macOS), `USTA_GLASS`, `USTA_TRANSPARENCY=reduced`, `USTA_CONTRAST=more`.

## When it says no

It ends with 2 when nothing was played and with 1 when the play fell, and one line says why and what to do: an unknown scene with the ones there are, a build without the driver with the command that builds it, the order that failed with the answer of the window, a play that did not end in time with its last words. What every order answered stays beside the place of the picture, as `<picture>.log`. A play that fell leaves no picture at that place: what the window showed at its end is kept as `<picture>.fell.png`, and the line of the error names it.

One start may take 120 seconds, and 300 when it records a film: every frame of a film is drawn on the wall. `--patience <seconds>` gives more.

## It ends what it started

At its end, at a failure, when the patience runs out, at `ctrl-c`, at a hang-up and at a `kill` the command stops the program by the number it was started with and removes the room. A program whose command was killed outright ends by itself five seconds after the patience. Should you ever end an Usta yourself, end it by the number it was started with, never by its name: the Usta of the person has the same one.

## Evidence

- A picture before and after the act, or a film of it, in a folder that is named in the report.
- For files and git a second look from outside of the window.
- What a demo cannot prove is said, see `Proof and skip reporting` in the map.

## Keep the map true

A map that is wrong is worse than none. `scripts/map-walk.sh [<since commit>]` compares it with the code that changed:

- which features the changed files touch, by the code, the scripts and the tests each file of the map names;
- one replay of each through `scripts/play.sh`, and the tests that hold it;
- the map as a whole, by `feature_map` of `ade-core`.

It prints one table and ends with 1 when the map and the code disagree. `--quick` only says what is touched, `--only <feature>` walks one. The workflow `map` walks once a day when `beta` moved since its last green walk.

Whether a sentence is still true the walk cannot tell. For every feature it lists: read its code from [references/sources.md](references/sources.md), look at its picture, correct its file. A wrong sentence of the map is corrected there. A fault of the app is reported and not described as a feature. A red walk is repaired as [references/daily-walk.md](references/daily-walk.md) says: one repair, one pull request.

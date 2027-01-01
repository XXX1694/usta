---
name: verify-usta
description: "Drive the real window of Usta without putting it on the screen: orders of keys and clicks, pictures, films, and the map of every feature. Use to prove a change of the app, to reproduce a report, or to look over a whole build."
disable-model-invocation: true
---

# Verify Usta

Usta has a driver. A debug build plays a script of orders in a window that nobody sees and takes pictures of it. The mouse, the keyboard and the foreground of the person stay theirs.

Read the file of the feature in [references/features](references/features/README.md) before driving. It says how a person gets there, which scene shows it and what goes wrong.

## Launch

```sh
cargo build -p ade-ui --features driver
```

One script by hand:

```sh
mkdir -p /tmp/usta-proof
printf 'wait 2500\nclick id:bar-settings\nwait 900\nscreenshot /tmp/usta-proof/settings.png\nquit\n' > /tmp/usta-proof/orders.txt
TMPDIR="$(mktemp -d /tmp/usta-ground.XXXX)" \
  USTA_SCRIPT=/tmp/usta-proof/orders.txt \
  GPUI_KIT_DRIVER=socket:/tmp/usta-proof/s GPUI_KIT_DRIVER_SIZE=1440x900 \
  USTA_TONGUE=en USTA_LOOK=black USTA_MOTION=reduced \
  perl -e 'alarm 120; exec @ARGV' target/debug/ade-ui --demo --scene home
```

Every order answers with a line of JSON. The program ends with 0 when all of them went through.

All ready scripts and scenes, in the sizes and languages one asks for:

```sh
SCENES="home chat" SIZES="1440x900" TONGUES="en" LOOKS="black" scripts/shots.sh target/debug/ade-ui /tmp/usta-proof
```

Real work instead of a demo: `--data /tmp/usta-proof/usta.db <throwaway folder>` in place of `--demo --scene <name>`.

## Doctor

- `usta: GPUI_KIT_DRIVER asks for a run without a window, but this build has no driver`: the program was replaced by a build without the feature. Build again.
- A picture that lacks the last change: the program is older than the sources. Build again.
- `this scene has no steps left`: start the scene anew.
- The path of the socket must stay under 100 letters.

## Drive

- `key`, `click`, `move`, `type`, `scroll`, `drag`, `down`, `up`, `resize`, `find`, `windows`, `target` come from the driver of GPUI Kit.
- `wait <ms>` moves the clock of the script, `rest <ms>` the one on the wall, `next` plays one step of a scene, `repeat <n> <order>`, `carry <x> <y> <file>` and `carry drop` bring files.
- `record start <file.mp4>` and `record stop` make a film.
- `scripts/films.sh <program> <folder>` plays `scripts/shots/film-night-*.txt`, `film-preview.txt` and `film-merge.txt` in English, Russian and Kazakh and joins the parts of a film: the films of `promo/catalogue`. `scripts/themes.sh` takes the pictures of `themes`.
- The environment: `USTA_LOOK`, `USTA_TONGUE`, `USTA_TEXT`, `USTA_DENSITY`, `USTA_MOTION`, `USTA_TIPS`, `USTA_STAGE_SERVICES`, `USTA_CROWD=<n>` (n more sessions in the scene, for a crowded strip); for the glass `USTA_DESK` (`white`, `black`, `picture`: what is painted behind the window, since a picture never has the blur of macOS), `USTA_GLASS`, `USTA_TRANSPARENCY=reduced`, `USTA_CONTRAST=more`.

## Evidence

- A picture before and after the act, or a film of it, in a folder that is named in the report. The folder outlives the cleanup.
- For files and git a second look from outside of the window.
- What a demo cannot prove is said, see `Proof and skip reporting` in the map.

## Cleanup

- `quit` ends the program. Otherwise end it by the number it was started with, never by its name: the Usta of the person has the same one.
- Remove the folder of `TMPDIR` and the throwaway project. Leave the evidence.

## Keep the map true

A map that is wrong is worse than none. Once a day, or after a day of many changes:

1. Compare the list in the map with its files, the doors with `crates/ade-ui/src/closed.rs`, and the last commits with the features they touch.
2. For every feature that changed read its code from [references/sources.md](references/sources.md) and correct the file.
3. Drive every feature that changed once.
4. A wrong sentence of the map is corrected there. A fault of the app is reported and not described as a feature.

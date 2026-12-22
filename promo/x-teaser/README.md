# Teaser for X

A 40 second film, 1920 × 1080 at 60 frames a second, and the link cover of the repository. Made with Remotion.

```sh
npm install
npm run studio
npm run score
npm run cry
npm run render
npm run cover
```

- `src/time.ts` holds the cuts, counted in beats at 120 a minute. Picture and music share them.
- `src/scenes` holds one file per scene, `src/parts` the window, the camera's space, the words, the logo and the ornament.
- One thread runs through it: the dot of the U flies out of the name, becomes the finger that touches the phone, comes back as the full stop of a sentence, and falls into the eye of the eagle.
- `public/film` holds recordings of Usta's own demo scenes; `capture` says how they were made.
- `audio/score.py` writes the music: a plucked string model of a dombra over drums, bass and a pad. Nothing in it is sampled. `audio/cry.py` makes the cry of the eagle the same way.
- `public/film` and `public/audio` are not in git: the films are recorded again as `capture` says, the score and the cry are written by `npm run score` and `npm run cry`, and the sound effects come from Mixkit, whose license does not allow to pass the files on:

| File in `public/audio` | Source |
| - | - |
| `air-woosh-deep.mp3` | https://assets.mixkit.co/active_storage/sfx/2604/2604-preview.mp3 |
| `air-woosh-quick.mp3` | https://assets.mixkit.co/active_storage/sfx/2605/2605-preview.mp3 |
| `whoosh-fast.mp3` | https://assets.mixkit.co/active_storage/sfx/1490/1490-preview.mp3 |
| `switch-tap.mp3` | https://assets.mixkit.co/active_storage/sfx/2585/2585-preview.mp3 |
| `switch-click-quick.mp3` | https://assets.mixkit.co/active_storage/sfx/2582/2582-preview.mp3 |
| `bass-hit-short.mp3` | https://assets.mixkit.co/active_storage/sfx/2299/2299-preview.mp3 |

Every screen shows the invented Harbor app and invented people.

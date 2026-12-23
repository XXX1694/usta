# Teaser for X

A 40 second film, 1920 × 1080 at 60 frames a second, and the link cover of the repository. Made with Remotion.

```sh
npm install
npm run studio
npm run sound
npm run render
npm run cover
```

- `src/time.ts` holds the cuts, counted in beats at 120 a minute. Picture and music share them.
- `src/scenes` holds one file per scene, `src/parts` the window, the camera's space, the words, the logo and the ornament.
- One thread runs through it: the dot of the U flies out of the name, becomes the finger that touches the phone, comes back as the full stop of a sentence, and falls into the eye of the eagle.
- `public/film` holds recordings of Usta's own demo scenes; `capture` says how they were made.
- `src/parts/Device.tsx` draws the body of a phone over the recording: a metal rim, keys, a black border and a real thickness. The mask follows the glass, so no corner is ever cut. `public/still/report.png` is the Harbor screen of the report at four times its size.
- The film is rendered at 3840 × 2160 and brought down to 1920 × 1080, so that thin and tilted lines stay clean.
- `audio/mix.py` (`npm run sound`) cuts the music to the picture, bar by bar, and puts the hall around the cry of the hawk.
- `public/film` and `public/audio` are not in git: the films are recorded again as `capture` says, and the licenses of the sounds do not allow to pass the files on.

| File in `public/audio` | Source |
| - | - |
| `source/music.mp3` | Written for this film with ElevenLabs Music v2.5 |
| `source/hawk.mp3` | Epidemic Sound, Birds, Bird Of Prey, Hawk Screeches 03 |
| `source/soft.mp3` | Epidemic Sound, Swooshes, Whoosh, Soft, Clean |
| `source/deep.mp3` | Epidemic Sound, Swooshes, Whoosh, Low, Sub, Cinematic 01 |
| `switch-tap.mp3` | https://assets.mixkit.co/active_storage/sfx/2585/2585-preview.mp3 |
| `switch-click-quick.mp3` | https://assets.mixkit.co/active_storage/sfx/2582/2582-preview.mp3 |

Every screen shows the invented Harbor app and invented people.

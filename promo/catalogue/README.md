# For a catalogue

What a list of tools or a catalogue asks for when Usta is entered there: the words in three languages and three short films. No script sends anything anywhere. Whoever enters Usta does it by hand, in the form that place asks for.

| File | What |
| - | - |
| [en.md](en.md), [ru.md](ru.md), [kk.md](kk.md) | Usta in one line, in 20 words and in 50 words, three tags, the links, the facts a form asks for and the words under each film |

The Kazakh page waits for a reader whose language it is.

## The films

Three films of 20 to 26 seconds, each in English, Russian and Kazakh. A film is 2880 × 1802 pixels at 30 frames a second: the driver draws the window of 1440 × 900 at twice its size. They are not in git. Anybody makes them again:

```sh
cargo build -p ade-ui --features driver
./scripts/films.sh target/debug/ade-ui ~/Movies/usta
TONGUES=ru FILMS=night ./scripts/films.sh target/debug/ade-ui ~/Movies/usta
```

| Film | Script | Scene of the demo | What happens |
| - | - | - | - |
| `night.mp4` | `scripts/shots/film-night-1.txt`, `film-night-2.txt` | `queue`, then `morning` | A task is written for 02:00 with the command that checks it. The morning shows every task as a bar, three of them are unfolded, and the summary is copied |
| `preview.mp4` | `scripts/shots/film-preview.txt` | `preview` | An agent walks through sign-in on a phone and says what it checked. The person takes the phone over and points at a field, which goes into the message |
| `merge.mp4` | `scripts/shots/film-merge.txt` | `road` | The diff is read and committed, the branch is pushed, a pull request is opened, its checks pass and it is merged |

- The driver plays a script in a window nobody sees, on a clock of its own, so a film is the same at every run. `record start` needs ffmpeg and a Mac: a program without Metal cannot record.
- Every screen shows the invented projects of the demo. No agent runs, no phone is connected and no server is asked.
- In the Russian and the Kazakh films the window speaks the language, but the conversation of the invented project stays half English. For a catalogue the three English films are the ones to send.
- The form of a task is the real one, but the demo has no queue to add to. The film of the night leaves the form filled and goes on in the morning of the demo.
- No pointer is drawn. What is pressed answers by itself.
- The two parts of `night.mp4` are joined with a fade of 0.4 seconds.

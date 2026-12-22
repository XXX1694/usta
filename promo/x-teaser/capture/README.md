# Recording Usta for the teaser

The scripts drive Usta's own demo scenes offscreen, on its scripted clock, at 60 frames a second and two pixels a point. They need a debug build with the `driver` feature.

| Script | Scene | Size | Gives |
| - | - | - | - |
| `a.txt` | `preview-pair` | 1440x900 | `a-pair.mp4`, two agents on one phone |
| `c.txt` | `preview` | 1440x900 | `c-take.mp4`, a person takes the phone over |
| `d.txt` | `board` | 1440x900 | `d-board.mp4`, the device board and its report |
| `e.txt` | `home` | 1440x900 | `e-home.mp4`, Home |
| `cover-code.txt` | `chat` | 1180x900 | `cover-code.png`, the window on the link cover |

```sh
USTA_SCRIPT="$PWD/a.txt" GPUI_KIT_DRIVER=socket:/tmp/usta-promo.sock GPUI_KIT_DRIVER_SIZE=1440x900 ade-ui --demo --scene preview-pair
```

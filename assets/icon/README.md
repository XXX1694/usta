# App icon

The mark of Usta, the head of an eagle, as a macOS app icon in a dark and a light version.

| File | What it is |
| - | - |
| `usta-mark.svg` | The mark alone, turquoise on nothing |
| `usta-alive.svg` | The mark at work: it is typed line by line, closes, and its eye lights up. The README shows it |
| `usta-dark.svg`, `usta-light.svg` | The icon on the 1024 px macOS grid: an 824 px tile with continuous corners, the shadow inside the margin |
| `usta-dark-small.svg`, `usta-light-small.svg` | The same for 16 to 64 px: a larger mark with a larger eye |
| `usta-dark.png`, `usta-light.png` | 1024 px renders |
| `usta-dark.icns`, `usta-light.icns` | Every macOS size, 16 to 1024 px |

The outline is the one the app draws (`crates/ade-ui/src/berkut/shape.rs`), in the turquoise accent `#2ddcc8` on black, or black on turquoise.

`build.py` writes all of these. It needs `rsvg-convert` (`brew install librsvg`) and `iconutil`, which ships with macOS:

```sh
python3 assets/icon/build.py
```

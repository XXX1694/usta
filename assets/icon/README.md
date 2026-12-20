# App icon

The embers mark as a macOS app icon, in a dark and a light version.

| File | What it is |
| - | - |
| `usta-dark.svg`, `usta-light.svg` | The icon on the 1024 px macOS grid: an 824 px tile with continuous corners, the shadow inside the margin |
| `usta-dark-small.svg`, `usta-light-small.svg` | The same for 16 to 64 px: no glow, dim embers brighter so all seven stay visible |
| `usta-dark.png`, `usta-light.png` | 1024 px renders |
| `usta-dark.icns`, `usta-light.icns` | Every macOS size, 16 to 1024 px |

The geometry is the app's own mark (`crates/ade-ui/src/embers.rs`): a centre ember and a ring of six at 0.27 of the mark, diameters from 0.15 to 0.24 of it, in the turquoise accent `#2fd3c1`. The icon freezes one moment of the flicker: three embers lit, two half lit, two dim.

`build.py` writes all of these. It needs `rsvg-convert` (`brew install librsvg`) and `iconutil`, which ships with macOS:

```sh
python3 assets/icon/build.py
```

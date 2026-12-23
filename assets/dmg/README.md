# The window of the disk image

What a person sees when they open `Usta.dmg`: the head of the eagle, written in the code of Usta, holds the app in its beak, and `mv Usta.app /Applications` shows the way to the folder.

| File | What it is |
| - | - |
| `window.tiff` | The picture behind the icons, for ordinary and Retina screens in one file |
| `build.py` | Draws the picture. The outline is the one of `assets/icon/build.py`, the text comes from `crates/ade-ui/src` |
| `layout.py` | Where the icons stand, the size of the window and of the text. Writes them into the `.DS_Store` of a mounted image, without Finder |

`scripts/bundle-macos.sh` puts all of it into the image. The picture is drawn by hand after a change; it needs `rsvg-convert` (`brew install librsvg`) and `tiffutil`, which ships with macOS:

```sh
python3 assets/dmg/build.py
```

Finder writes the names under the icons in black on any picture, in the dark appearance too, so each stands on a turquoise plate.

The picture is larger than the window, so a window that is pulled wider stays black.

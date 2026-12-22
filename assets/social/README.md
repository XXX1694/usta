# Link preview

`preview.png` (1280 × 640) is the image GitHub shows when someone shares a link to the repository; it is set in the repository settings under Social preview. `build.py` renders it from the dark app icon in Manrope (`fonts/`, SIL Open Font License 1.1) and the app's JetBrains Mono. It needs `rsvg-convert` (`brew install librsvg`):

```sh
python3 assets/social/build.py
```

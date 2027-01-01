# Themes of the community

Usta wears six themes of its own. The ones in this folder were made by people who use it. A theme is one small text file: colours, and nothing that runs.

## Wear one

1. Open the theme in this folder and download the file.
2. In Usta open `Settings` > `Look` > `Add theme…` and choose it.

Usta copies the file into its own folder, wears it at once and lists it among its themes.

A theme from this folder brings colours and nothing else: your density and your font stay as you set them. A theme file of your own, or one a friend gave you, may say more. With a table `[font]` Usta wears its font of code, and its font of the window while `Font` in Settings says `As in the theme`. With a table `[pace]` it sets that density when you put the theme on. No file here has either, the check refuses them.

## Send yours

A pull request with one file, `themes/<name>.toml`, and nothing else.

1. Begin in Usta: wear the theme that is closest to yours and press `Save as file…`. The file it writes names every colour.
2. Put your colours into the file and take it in with `Add theme…`. Usta keeps its copy in `~/Library/Application Support/Usta/themes`. Change that copy, come back to the window, and it is read again.
3. When Settings says that colours were moved, some text did not read on its ground and Usta moved it. Press `Save as file…` once more: what it writes now holds the colours as they are shown.
4. Take the last table, `[pace]`, out of that file with the empty line above it, and the table `[font]` if there is one. `Save as file…` writes your density there, and your font when you chose one, and a theme of the gallery changes neither for the people who add it. What is left is the file to send.
5. Name the file in small Latin letters, digits and hyphens. The `name` inside it is what people read in the list: letters of any alphabet, digits, spaces and hyphens.

The picture of a theme is made by whoever merges it, with `scripts/themes.sh`.

## What the check holds

`cargo test -p ade-ui --lib look::`, `contrast::` and `session_sign::` read every file of this folder the way Usta reads a theme of one's own, and hold it to the rules of the six themes of Usta. They fail when:

- the file is refused, is larger than 64 KB or names a key that Usta does not know;
- a colour would be moved. Text, quiet text, the accent, red, green and every colour of code read at 4.5 to 1 on each ground they stand on; marks, signs, the lines of fields and switches at 3 to 1. The same holds on glass over a white, a black and a coloured desktop, and with Increase contrast;
- the three levels of text, plain, soft and quiet, are not in that order on the page, or do not stay apart and in their order with Increase contrast. A dark theme whose text stands about 16 to 1 on its page, or more, leaves room for that;
- the file names a density or a font;
- the file is not what `Save as file…` writes less `[pace]` and `[font]`, letter for letter;
- the accent could be taken for the amber of "waits for you" or the red of "failed", or the colour of a session for one of those or for the green of what passed;
- the name is empty, holds more than letters, digits, spaces and hyphens, or is taken: by another theme here or by a theme of Usta in English, Russian or Kazakh;
- the page, the text and the accent all stand closer to another theme than an eye can tell side by side;
- the folder holds anything but themes, the pictures of those themes and this page. It is read as git holds it, so what git ignores, a `.DS_Store` of Finder, does not count.

## What the check cannot see

- Whether it is calm. Usta is flat: one accent, hairlines, nothing that glows. A theme that shouts is sent back.
- Whether it is yours. The palette of another product, or the colours of a brand under its name, stay out.

## The themes

### Qongyr

Dark. [`qongyr.toml`](qongyr.toml)

![Qongyr](previews/qongyr.png)

### Tuman

Light. [`tuman.toml`](tuman.toml)

![Tuman](previews/tuman.png)

### Zhusan

Dark. [`zhusan.toml`](zhusan.toml)

![Zhusan](previews/zhusan.png)

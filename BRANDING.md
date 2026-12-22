# Branding

One language. Every level.

The emblem joins a serpent, the letter A and a crossbar inspired by the sign of infinity. It
stands for the cyclical time of [Aion](https://vicente-pilonetto.github.io/Aion-Lang/name.html),
and its colors are those of [Vytra UI](https://github.com/Vicente-PIlonetto/VytraUI). All files
are in [`assets/branding`](assets/branding).

## Which file to use

| File | For |
| --- | --- |
| `svg/aion-logo-flat.svg` | The logo with its name, on dark backgrounds |
| `svg/aion-logo-white.svg` | The same in one color, on dark backgrounds or photos |
| `svg/aion-logo-dark.svg` | The same in one color, on light backgrounds |
| `svg/aion-symbol-flat.svg` | The emblem alone, on dark backgrounds |
| `svg/aion-symbol-dark.svg` | The emblem alone, on light backgrounds |
| `svg/aion-symbol-minimal.svg`, `-dark.svg` | The emblem at 32 pixels or less |
| `svg/aion-file-icon.svg` | A document of AION, at 48 pixels or more |
| `png/aion-logo-glass.png` | The frosted glass logo, for presentations and marketing |
| `png/aion-symbol-glass.png` | The frosted glass emblem |
| `icons/windows/*.ico` | Windows, from 16 to 256 pixels |
| `icons/macos/*.icns` | macOS, from 16 to 1024 pixels |
| `icons/linux/hicolor` | Linux, in the folders of an icon theme |
| `terminal/*.txt` | The emblem as text, for `aion` and `aion about` |
| `editors/vscode/icons` | The VS Code extension and its `.aion` files |
| `source/` | The approved images as they were delivered. Do not edit them |

`aion` is the icon of the program and `aion-file` that of a source file. The installers do not
register them with the system yet.

## Colors

| Token | Value | Use |
| --- | --- | --- |
| Background | `#10141C` | Dark backgrounds, and the logo on light ones |
| Accent, Vytra Blue | `#8BBCEA` | The emblem |
| Primary text | `#F1F5F9` | The name, and text on dark backgrounds |
| Secondary text | `#A3AEC2` | The outline of the document, and captions |
| OLED | `#000000` | Black backgrounds |

Vytra Blue on `#10141C` has a contrast of 9.2:1. On white it has only 2:1, which is why light
backgrounds need the dark files or a dark square behind the emblem.

## Rules

- Leave space around the logo of at least the width of the serpent's body.
- Keep the logo with its name at 96 pixels of height or more. Below that, use the emblem.
- Do not stretch, rotate, redraw or recolor it, and do not add shadows or outlines.
- Do not put the blue or white files on light backgrounds.
- Do not trace the glass images. They stay PNG files.
- In running text, write "AION" or "AION Lang". The name in the logo is always lowercase.

## Sizes

Checked at 16, 24, 32, 48, 64, 128 and 256 pixels on `#10141C` and on white:

- At 16 pixels the A and its crossbar can be told, but the head of the serpent cannot.
- From 24 pixels the head can be told, and from 48 its eye.
- The document icon is made for both backgrounds but is pale on white, as its approved colors
  are light. At 32 pixels or less its outline would blur, so `aion-file` holds the minimal
  emblem there.

## How the files were made

- The flat images were traced into lines and curves and compared with the originals. The
  emblem differs in less than 0.1% of the image, all of it along the edges.
- The name is set in Poppins Regular, whose outlines matched the letters of the image. They are
  paths, so the font is not needed. Poppins is under the
  [SIL Open Font License](https://github.com/google/fonts/blob/main/ofl/poppins/OFL.txt).
- The glass images only lost the specks of background around the art. Its own pixels are
  untouched.
- The text versions are the same SVG files, sampled at 40 columns, or at 24 for the minimal
  emblem. `blocks` uses the half blocks of Unicode and `ascii` only ASCII.
- `scripts/build-icons.py` makes the icons and the text versions from the SVG files. `scripts/test-branding.py`
  checks the files, and runs in CI.

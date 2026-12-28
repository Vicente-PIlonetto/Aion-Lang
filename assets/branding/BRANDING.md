# Branding

One language. Every level.

The emblem has two faces, as [Isimud](https://vicente-pilonetto.github.io/Isimud/name.html) does,
the messenger of the god Enki in the myths of Sumer: one looks to people and the other to the
machine. Above them is the crown with horns that gods wear in the art of Mesopotamia, and below
them a ziggurat, whose steps are the levels of the language. Its colors and straight corners are
those of [Vytra UI](https://github.com/Vicente-PIlonetto/VytraUI). All files are in
[`assets/branding`](.).

## Which file to use

| File | For |
| --- | --- |
| `svg/isimud-logo-flat.svg` | The logo with its name, on dark backgrounds |
| `svg/isimud-logo-white.svg` | The same in one color, on dark backgrounds or photos |
| `svg/isimud-logo-dark.svg` | The same in one color, on light backgrounds |
| `svg/isimud-symbol-flat.svg` | The emblem alone, on dark backgrounds |
| `svg/isimud-symbol-dark.svg` | The emblem alone, on light backgrounds |
| `svg/isimud-symbol-minimal.svg`, `-dark.svg` | The emblem at 32 pixels or less |
| `svg/isimud-cuneiform.svg` | The name in the signs of Sumer, for ornaments |
| `svg/isimud-file-icon.svg` | A document of Isimud, at 48 pixels or more |
| `png/isimud-symbol-glass.png` | The frosted glass emblem, for presentations and marketing |
| `icons/windows/*.ico` | Windows, from 16 to 256 pixels |
| `icons/macos/*.icns` | macOS, from 16 to 1024 pixels |
| `icons/linux/hicolor` | Linux, in the folders of an icon theme |
| `installer/*.bmp` | The pictures of `isimud-setup.exe` |
| `terminal/*.txt` | The emblem as text, for `isimud` and `isimud about` |
| `editors/vscode/icons` | The VS Code extension and its `.izu` files |
| `source/` | The approved images as they were delivered. Do not edit them |

`isimud` is the icon of the program and `isimud-file` that of a source file. The installers do not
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

- Leave space around the logo of at least a tenth of its height.
- Keep the logo with its name at 96 pixels of height or more. Below that, use the emblem.
- Do not stretch, rotate, redraw or recolor it, and do not add shadows or outlines.
- Do not put the blue or white files on light backgrounds.
- Do not trace the glass image. It stays a PNG file.
- In running text, write "Isimud". The name in the logo is always lowercase.

## Sizes

Checked at 16, 24, 32, 48, 64, 128 and 256 pixels on `#10141C` and on white:

- Up to 32 pixels only the two faces and their horns are drawn, with a wider gap between them. At
  16 pixels the noses can still be told.
- From 48 pixels the whole emblem is drawn, with its eyes, its crown and the ziggurat.
- The document icon is made for both backgrounds but is pale on white, as its colors are light. At
  32 pixels or less its outline would blur, so `isimud-file` holds the minimal emblem there.

## How the files were made

- The flat images were traced into straight lines, with both halves made equal.
- The name is set in Inter. Its letters are paths, so the font is not needed. Inter is under the
  [SIL Open Font License](https://github.com/rsms/inter/blob/master/LICENSE.txt).
- The name in cuneiform, 𒀭𒉽𒅊𒉣, has the signs of Noto Sans Cuneiform, which is under the same license.
- The band of the site, `site/assets/seal.svg`, repeats the emblem and that name, as a cylinder seal
  does when it rolls over clay.
- The glass image only lost its background.
- The text versions are the same SVG files, sampled at 48 columns, or at 24 for the minimal
  emblem. `blocks` uses the half blocks of Unicode and `ascii` only ASCII.
- `scripts/generate/icons.py` makes the icons and the text versions from the SVG files. `scripts/test/branding.py`
  checks the files, and runs in CI.

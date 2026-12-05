# fInk · 一笔成式

Draw one closed outline and watch a chain of Fourier circles draw it again,
for Gizlet handhelds and desktops. fInk reads each point (x, y) of the
outline as the complex number x + iy and writes the whole shape as one
formula:

```text
z(t) = Σ r·e^(i(kt + φ))
```

Each term is a circle of radius r turning k times per turn of t, starting at
angle φ. The circles ride on each other's rims, largest first, and the last
tip is the pen. Add or remove terms and the curve, the circles and the
formula change together. It is for anyone curious about how a sum of
turning circles can draw a cat.

![A cat drawn by sixteen circles](docs/screenshots/plot.png)

## First version

- **Library:** eight built-in silhouettes and your own saved drawings.
- **Draw and save:** press confirm to put the pen down, draw with the left
  stick, nudge with the D-pad, press confirm again to close the outline, and
  name it. The stroke, the coefficients and the chosen number of terms are
  saved.
- **One chain, one formula:** up to 60 terms with |k| ≤ 40, ordered by size;
  Select opens the formula full screen and highlights the newest term.
- **Share by QR code:** the link carries the shown terms, and
  [idy.github.io/fink](https://idy.github.io/fink/) replays the curve on a
  phone and copies the formula.

## Controls

| Handheld | Keyboard | Does |
| --- | --- | --- |
| D-pad | Arrows, WASD | Choose; change the number of terms (left/right); scroll the formula (up/down); nudge the pen while drawing |
| Left stick | | Draw |
| A | Space, Enter, K | Open; pen down and finish; pause or play |
| B | Backspace, J | Back, discard the stroke, or erase a letter |
| X | I | Show the original outline; delete a drawing |
| Y | U | Share as a QR code |
| L / R | Q / E | Switch tabs; slower / faster |
| Select | O | Show or hide the formula |
| Start | P | Finish naming a drawing |
| FN | | Back to the Gizlet Launcher |

On a desktop the mouse also draws. Controls follow the player's Gizlet mapping
(`GIZLET_INPUT_CONFIG`, with Escape, Tab, F1–F12 and modifiers reserved for the
system) or the defaults above; when no mapping file is set, A and B follow the
handheld Launcher's swap setting (`GIZLET_SWAP_AB`). The app speaks Simplified
Chinese, or English when `GIZLET_LANG` starts with `en`.

Drawings are saved as `drawings/sketch-NNNN.fink` under `GIZLET_SAVE_DIR`
(`./save` on a desktop run), and each silhouette's term count in
`presets.txt`. The format is described in `src/save.rs`.

## Share links

`https://idy.github.io/fink/?v=1&n=NAME&z=TERMS` lists `k r φ` for each shown
term, largest first, as signed integers: r in tenths and φ in hundredths of a
radian. `1+615+173-2+40-42` is 61.5e^(i(t + 1.73)) + 4e^(i(−2t − 0.42)). The
handheld (`src/share.rs`) and the page (`web/fink.js`) are both tested
against `web/fixture.txt`.

## Platforms

Gizlet OS handhelds (R36S, 640×480), Windows x64, and macOS on Apple silicon
and Intel. The app draws a 640×480 canvas and scales it to any window.

Interface text, button labels, numbers and formulas use rayui v0.4.1.
On Gizlet OS it reads Gizlet Sans from `GIZLET_FONT_DIR`. On desktops and
older Runtimes it uses rayui's bundled fonts when the Runtime pair is
unavailable. Work names and handwritten headings use Fink Kai in both languages.

## Develop

Toolchain: Rust 1.88 or newer (developed with 1.100), CMake and libclang for
raylib-sys's desktop raylib build, Python 3.11 or newer for packaging, and
Node.js 20 or newer for the web page's tests.

- **macOS**: `xcode-select --install`, `brew install cmake llvm python node`,
  and `rustup target add aarch64-apple-darwin x86_64-apple-darwin` for
  packages.
- **Linux**: `build-essential cmake libclang-dev libgl1-mesa-dev libx11-dev
  libxcursor-dev libxi-dev libxinerama-dev libxrandr-dev`, `python3` and
  `nodejs`.
- **Windows**: Visual Studio's C++ tools, CMake, LLVM (set `LIBCLANG_PATH`)
  and Git Bash to run the scripts.
- **Gizlet OS package**: `zig` 0.17, `rustup target add
  aarch64-unknown-linux-gnu`, and runtime 1's raylib from a
  [gizlet/os](https://github.com/gizlet/os) checkout: `bazel build
  --config=r36s //runtime:raylib`, then `export
  GIZLET_RAYLIB_LIB=/path/to/os/bazel-bin/runtime`.

| Command | Does |
| --- | --- |
| `./scripts/dev.sh run` | Runs the app in a desktop window with keyboard, mouse and gamepad |
| `./scripts/dev.sh build` | Builds the desktop executable |
| `./scripts/dev.sh test` | Runs the unit tests, glyph coverage and scripted screen flows |
| `./scripts/dev.sh package [TARGET...]` | Writes `.gzl` packages to `dist/`: the Gizlet OS package by default, or the named desktop targets. Set `PYTHON` if `python3` is older than 3.11 |
| `node --test web/fink.test.mjs` | Tests the web page's link parser and formula against the same fixture |

Install a package on a handheld with `gizlet install dist/<file>.gzl`. Preview
the web page with `python3 -m http.server --directory web`.

### Screenshots and Store art

The app renders its own screenshots, cover and icon:

```sh
FINK_CAPTURE=shot.png FINK_SCENE=plot ./target/debug/fink
```

Scenes are `library`, `mine`, `delete`, `draw`, `name`, `plot`, `plot-few`,
`outline`, `formula`, `share`, `type-sample` (mixed text and formula indices),
`cover` (1920×1080) and `icon` (1024×1024);
the others capture at 1280×960. `scripts/store-art.sh` regenerates the
1280×720 Store cover, icon and 640×480 screenshots. Set `FINK_WINDOW=640x480` to
inspect native handheld sizing, and set or unset `GIZLET_FONT_DIR` to
compare Runtime and fallback text. After adding text, run
`scripts/subset-font.py` on LXGW WenKai Medium to rebuild the Chinese font
subset.

## Key files

| Path | Contents |
| --- | --- |
| `src/fourier.rs` | Resampling, the complex Fourier transform, terms and the chain |
| `src/plot.rs` | The drawing machine and the formula sheet |
| `src/pen.rs` | The drawing board |
| `src/name.rs` | The on-screen keyboard for names |
| `src/app.rs` | The library, screen flow, share and delete cards |
| `src/share.rs` | Share links, QR codes and the formula as text |
| `src/save.rs` | Saved drawings and term counts |
| `src/shapes.rs` | The built-in silhouettes |
| `src/capture.rs` | Screenshot scenes, Store cover and icon |
| `src/i18n.rs` | Every string in Chinese and English |
| `src/text.rs`, `src/gfx.rs`, `src/ui.rs` | Fonts, drawing kit and shared widgets |
| `src/input.rs` | Keyboard, mouse, gamepad and handheld controls via `gizlet-device-input` |
| `web/` | The share page at idy.github.io/fink |
| `gizlet.toml`, `store/` | Store metadata and listing pages |
| `scripts/package.sh`, `scripts/pack.py` | Package builds |

## License

MIT, see [LICENSE](LICENSE). Bundled fonts use the SIL Open Font License or Apache 2.0, and
some input and packaging code comes from The Little Prince (MIT); see
[ASSETS.md](ASSETS.md).

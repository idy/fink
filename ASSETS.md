# Assets and borrowed code

The app draws its own artwork, and its silhouettes are built from original
coordinates in `src/shapes.rs`. The Store icon, cover and screenshots are
rendered by the app itself (`FINK_SCENE`, see the README).

| Item | Source | License | In the repository |
| --- | --- | --- | --- |
| Atkinson Hyperlegible | [google/fonts `ofl/atkinsonhyperlegible`](https://github.com/google/fonts/tree/main/ofl/atkinsonhyperlegible) | SIL OFL 1.1 | `assets/fonts/AtkinsonHyperlegible-Regular.ttf`, `assets/fonts/AtkinsonHyperlegible-OFL.txt` |
| Fink Kai, a subset of LXGW WenKai Medium v1.530 renamed as the OFL's Reserved Font Name requires | [lxgw/LxgwWenKai](https://github.com/lxgw/LxgwWenKai) | SIL OFL 1.1 | `assets/fonts/FinkKai-Medium.ttf`, `assets/fonts/LXGWWenKai-OFL.txt`; made by `scripts/subset-font.py` |
| Input, evdev, font atlas and packaging code | [The Little Prince](https://github.com/li3g/little-prince) via [Math Puzzle House](https://github.com/idy/math-puzzle) (evdev from gizlet/os's launcher) | MIT | `src/input.rs`, `src/evdev.rs`, `src/text.rs`, `scripts/`; notice in `third_party/little-prince-LICENSE.txt` |
| QR codes | [qrcodegen](https://crates.io/crates/qrcodegen) crate | MIT | `Cargo.lock` |

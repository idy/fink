# Assets and borrowed code

The app draws its own artwork, and its silhouettes are built from original
coordinates in `src/shapes.rs`. The Store icon, cover and screenshots are
rendered by the app itself (`FINK_SCENE`, see the README).

| Item | Source | License | In the repository |
| --- | --- | --- | --- |
| rayui and its fallback fonts (Inter, Space Grotesk, Droid Sans Fallback) | [gizlet/rayui v0.4.1](https://github.com/gizlet/rayui/tree/v0.4.1) | MIT, SIL OFL 1.1 (Inter and Space Grotesk), Apache 2.0 (Droid Sans Fallback) | Pinned in `Cargo.lock`. `scripts/pack.py` copies the notices from the resolved dependency into every package. Gizlet Sans comes from the Runtime. |
| gizlet-device-input | [gizlet/device-input v1.4.2](https://github.com/gizlet/device-input/tree/v1.4.2) | MIT | Pinned in `Cargo.lock`. `scripts/pack.py` copies the notice from the resolved dependency into every package. |
| Fink Kai, a subset of LXGW WenKai Medium v1.530 renamed as the OFL's Reserved Font Name requires | [lxgw/LxgwWenKai](https://github.com/lxgw/LxgwWenKai) | SIL OFL 1.1 | `assets/fonts/FinkKai-Medium.ttf`, `assets/fonts/LXGWWenKai-OFL.txt`; made by `scripts/subset-font.py` |
| Input auto-repeat, text wrapping and packaging code | [The Little Prince](https://github.com/li3g/little-prince) via [Math Puzzle House](https://github.com/idy/math-puzzle) | MIT | `src/input.rs`, `src/text.rs`, `scripts/`; notice in `third_party/little-prince-LICENSE.txt` |
| QR codes | [qrcodegen](https://crates.io/crates/qrcodegen) crate | MIT | `Cargo.lock` |

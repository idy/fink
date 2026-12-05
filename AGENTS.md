# fInk

A Fourier drawing app for Gizlet handhelds and desktops in Rust + raylib: a chain of circles redraws a closed outline as one complex series z(t). Setup, controls, and key files are in [README.md](README.md).

## Commands

Run these from the repository root. `./scripts/dev.sh test` must pass before each commit. Also run `./scripts/dev.sh package` after changing the build, packaging, assets, or `gizlet.toml`.

| Command | Does |
| --- | --- |
| `./scripts/dev.sh run` | Runs the app in a desktop window |
| `./scripts/dev.sh build` | Builds the desktop executable with the committed `Cargo.lock` |
| `./scripts/dev.sh test` | Runs unit tests, glyph coverage and scripted screen flows without a display |
| `./scripts/dev.sh package` | Writes the `.gzl` packages declared in `gizlet.toml` to `dist/` |
| `node --test web/fink.test.mjs` | Tests the share page against `web/fixture.txt` |

Run `cargo fmt` and `cargo clippy` before committing. After changing anything drawn, render the affected scenes with `FINK_CAPTURE` and look at them.

## Gizlet rules

- `gizlet.toml` describes the app for the Store and devices, as the [format specification](https://github.com/gizlet/gizlet/blob/main/docs/gizlet-toml.md) defines. Keep `id`, the package targets, and the save layout compatible with released versions.
- Every push to `main` publishes `<version>-dev.<run number>` to the Store's dev channel. Tag `v<version>` on a commit in `main` to publish a stable release, then raise `version` in a pull request. Keep the version in `gizlet.toml` plain (no `-` or `+` suffix).
- Design for the R36S: a 640×480 screen, every screen usable with the D-pad, A, and B, and keyboard equivalents on desktop. Controls follow `gizlet-device-input` (`GIZLET_INPUT_CONFIG` and `GIZLET_SWAP_AB`).
- Keep saves and app state under `GIZLET_SAVE_DIR`. Choose localized text from `GIZLET_LANG`.
- Ship only code and assets the project may redistribute. Record each third-party asset in `ASSETS.md` and keep the license notices of copied code.
- Keep `README.md` and this file current when commands, controls, structure, or rules change.

## Project rules

- The share link format (`?v=1&n=…&z=…`) is read by phones long after a release. Keep old links working; change `v` only with a parser for the old version.
- `src/share.rs` and `web/fink.js` must agree. Change both together and keep `web/fixture.txt` as their shared test.
- Every string lives in `src/i18n.rs` in both languages. Measure and draw interface text with rayui. Keep Fink Kai for work names and handwritten headings. Rebuild its subset with `scripts/subset-font.py` if the glyph test fails.
- Keep screens testable without a window: they update from `Input` and `Lang` only.

Started with [gizlet/skill](https://github.com/gizlet/skill) at bde200510b30d19e2c28f74697e6511548041432. Use its migration guide to adopt newer conventions.

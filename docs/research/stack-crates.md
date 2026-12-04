# Crates named by the plan

Date: 2026-12-04 · Author: lead (claude-opus-5-5)

## Question
Do the crates the plan names exist, at which versions, and are their licences compatible with
GPL-3.0-only?

## Answer
All exist and all use licences that `deny.toml` allows. Versions are the newest on crates.io on
2026-12-04, read with `cargo info` and `cargo search`.

## Evidence

| Crate | Version | Licence | MSRV | Used for |
| --- | --- | --- | --- | --- |
| smithay | 0.7.0 (git master preferred, see smithay.md) | MIT | 1.80.1 | compositor |
| calloop | 0.14.5 | MIT | 1.86.0 | compositor event loop |
| iced | 0.14.0 | MIT | 1.88 | shell UI candidate, settings app |
| iced_tiny_skia | 0.14.1 | MIT | | iced software renderer |
| taffy | 0.16.1 | MIT | 1.85 | layout in the own-kit option |
| cosmic-text | 0.19.0 | MIT OR Apache-2.0 | 1.89 | text shaping |
| resvg | 0.50.0 | Apache-2.0 OR MIT | 1.85.0 | SVG icons |
| tiny-skia | 0.12.0 | BSD-3-Clause | | software painting |
| accesskit | 0.25.2 | MIT OR Apache-2.0 | 1.87 | accessibility (M6) |
| tokio | 1.54.1 | MIT | | services runtime |
| zbus | 6.6.0 | MIT | 1.89 | D-Bus services (niri still uses 5) |
| bon | 3.10.3 | MIT OR Apache-2.0 | 1.88.0 | builders, in use |
| syn | 2.0.119 and 3.0.10 | MIT OR Apache-2.0 | | code_style_check uses 2 |
| ra-ap-rustc_lexer | 0.186.0 | MIT OR Apache-2.0 | | code_style_check comment rule |
| input (libinput) | 0.10.0 | MIT | | through smithay |
| xkbcommon | 0.9.0 | MIT | | keyboard |
| wayland-protocols | 0.32.13 | MIT | | protocol bindings |
| wayland-protocols-wlr | 0.3.12 | MIT | | layer-shell, screencopy |
| proptest | 1.12.0 | MIT OR Apache-2.0 | | property tests |
| tracing / tracing-subscriber | 0.1.44 / 0.3.23 | MIT | | logging |

- The workspace compiles with Rust 1.98.0 (edition 2024); every MSRV above is lower.
- `cargo deny check licenses bans sources` passes on the current lockfile.

## Risks and unknowns
- syn 3 exists (3.0.10); code_style_check stays on syn 2 until a task migrates it.
- zbus 6 is newer than what niri uses; the M5 service tasks verify its API.

## Recommendation
Use these versions, add each crate in the task that first needs it, and let the per-milestone
upgrade task move them.

approve

follow-up:
1. crates/theme/src/surface_colours.rs:3: `LIGHT_SURFACE` and `DARK_SURFACE` are raw `[u8; 4]` arrays converted in `surface_colour`; `Colour` constants, as in `title_bar_tokens.rs`, would read the same way as the other tokens.

approve

follow-up:
1. crates/theme/src/surface_colours.rs:7: `if matches!(scheme, ColourScheme::Light) { .. } else { DARK_SURFACE }` replaces the exhaustive `match` that `title_bar_tokens.rs:98` and `shadow_tokens.rs:58` use; a third `ColourScheme` variant would silently get the dark surface instead of a compile error. Return to `match scheme { ColourScheme::Light => LIGHT_SURFACE, ColourScheme::Dark => DARK_SURFACE }`.

approve

follow-up:
1. crates/compositor/src/shadow_extent.rs:5 repeats the token selection of crates/compositor/src/shadow_textures.rs:39-44 (`ShadowTokens::for_scheme(ColourScheme::DEFAULT)` and the focused or unfocused branch), a small DRY breach below the duplicate checkers' threshold. When the scheme stops being `DEFAULT`, both must change together; one `shadow_for(focused) -> Shadow` helper used by both would keep the drawn shadow and its extent in step.

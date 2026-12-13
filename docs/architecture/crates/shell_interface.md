# Crate `shell_interface` (`openlde_shell_interface`)

The shell UI painted into pixel buffers: dock, start menu, popups, splash screens, notifications, on-screen display and lock screen. The compositor uploads each surface as a texture.

## Responsibilities

- Widgets and layouts built only from `openlde_theme` tokens; no literal colours or sizes.
- Each popup is a pure view of a state struct built from service events; controls send commands, never fake state.
- Layout and painting run inside `catch_unwind` panic boundaries: a panicking widget resets to its empty state.
- Snapshot tests render every surface offscreen in light and dark.

## Main types and data flow

`PanicBoundary` wraps one widget operation. A successful operation returns `BoundaryOutcome::Completed`; a panic increments the reset count, logs the widget name and panic message, then returns `BoundaryOutcome::Reset`. Callers can use `unwrap_or_reset` to select a fallback view. The boundary reads string panic payloads and logs a generic message for other payloads. It leaks unknown payloads so their destructors cannot abort the process during recovery. This boundary contains shell UI work and does not access Smithay or compositor state.

Title bar buttons are right-aligned using the theme height, diameter and centre spacing. Their square bounds are hit targets; remaining points inside the bar are draggable. The title occupies the space before the minimize button, clipped to the window.

`TitleBarPainter::paint` takes a `TitleBarLayout` and paints the themed background with rounded top corners and the three button glyphs using tiny-skia. It converts the premultiplied pixels to straight alpha and returns a `ShellImage`: a width, a height and row-major RGBA bytes, four per pixel. `paint` leaves the title area empty. A layout built with `hovered(part)` fills that button's circle, the button diameter wide, with `button_hover_background`, or `close_hover_background` for the close button, under its glyph; `DragArea` has no button and paints nothing extra. A layout is inactive unless built with `active(true)`. An inactive bar strokes its glyphs in `button_glyph` (`icon/default`), an active one in `active_button_glyph` (`icon/strong`).

`TitleBarPainter::paint_with_title` paints the same bar and then the window title as one line, in `title_text` (`text/primary`) on an active bar and `inactive_title_text` (`text/secondary`) on an inactive one, at `title_font_size` and `title_font_weight`. The line is centred horizontally in `title_bounds` by its advance width. Vertically the capitals are centred, not the line box: a flat capital "H" is rasterized with the same font, size and hinting as the title, and the title is shifted by whole pixels until the free rows above and below that capital differ by at most one, the extra row below. Ascenders, dots and descenders may reach further, and every title shares the same baseline. Glyph pixels outside the title columns are dropped, so the title never reaches the buttons. Control characters and line or paragraph separators are shown as spaces.

Only the shaped width decides elision, never the number of characters. A title wider than the title area is cut at a character boundary and ends in "…"; a binary search over the cut positions measures the shaped width of each candidate. If not even the ellipsis fits, no title is painted. To bound the work for a long client title, the first 256 characters are shaped and measured, and this beginning is doubled while it fits and the title goes on. The first beginning that overflows is the text that gets cut, so the rest is never shaped; this assumes a title is not narrower than its own beginning. The full width of `title_bounds` is used for measuring and centring, however wide the bar is.

Text uses cosmic-text over a font database holding only the two Noto Sans faces in `assets/fonts/noto-sans/`, embedded with `include_bytes!` (ADR-0031), never system fonts. The font system and glyph cache are built for each titled paint and read no files.

`ShadowNinePatch::paint` returns the window shadow of a `Shadow` as a `PaintedImage`: a straight-alpha black `ShellImage` whose alpha includes the shadow's opacity, and its nine-slice insets as `(left, top, right, bottom)` in pixels. The shape casting the shadow is a rectangle rounded by `corner_radius × scale` whose edges lie `blur_radius × scale` pixels inside the texture's edges; the offset is not painted, the compositor applies it when it places the quads. Between the insets the columns are all alike and so are the rows, so those strips stretch to any window size. The shape is filled with tiny-skia and its coverage is blurred by three box blurs in each direction, in integers, whose radii add up to one pixel less than the margin. That approximates a Gaussian, ends exactly at the margin, and keeps the stretched strips identical. Each inset is twice the margin plus the radius, the strip between them is 4 px, and so the texture side is about 206 px for the focused shadow at scale 1.

`ArithmeticQuery` is the calculator behind Spotlight (ADR-0030): pure text in, number or `ArithmeticError` out. `from_text` splits the text into tokens and reads them with a recursive descent parser that computes each value as it goes, so a query holds only its outcome and `evaluate` returns it. It returns `None`, which means "search applications only", for malformed or unfinished text and for text that asks for no calculation: an expression needs two numbers or a minus sign directly before a parenthesis. From loosest to tightest the operators are `+ -`, then `* / %`, then unary minus, then the right-associative `^`; an exponent may start with a minus sign, so `2^-1` is `0.5`. There is no unary plus. Any Unicode whitespace between tokens is ignored, and so is leading and trailing whitespace, because pasted text may carry tabs or newlines. Whitespace still ends a number, so `2 3` is not an expression. Parentheses, minus signs and exponents nest at most 128 deep; deeper text is not an expression, which bounds the stack for any input. Every number and every intermediate value must be finite, else the outcome is `OutOfRange`; the first error in reading order wins.

`ArithmeticResult::display` rounds to 12 significant digits and drops trailing zeros and the sign of zero. When the rounded value is at least 10^15, or non-zero and below 10^-6, it uses the exponent form `1.5e+15`.

## Boundaries

- May depend on: `openlde_theme`, `openlde_configuration`, `openlde_window_management`, `openlde_application_launch`. The graph is enforced from `tools/code_style_check/allowed_dependencies.toml`. Its tests may also use `openlde_end_to_end_testing`, as a dev-dependency only.
- Built in: M2 (dock, start menu, UI spike), M4 (splash), M5 (system popups), M6 (lock screen).

## Public interface

Generated by `cargo run -q -p code_style_check -- --print-interface shell_interface`; `scripts/check` fails when it no longer matches the code.

```public-interface
arithmetic_error.rs: enum ArithmeticError { DivisionByZero, OutOfRange }
arithmetic_query.rs: impl ArithmeticQuery: fn evaluate(&self) -> Result<ArithmeticResult, ArithmeticError>
arithmetic_query.rs: impl ArithmeticQuery: fn from_text(text: &str) -> Option<Self>
arithmetic_query.rs: struct ArithmeticQuery
arithmetic_result.rs: impl ArithmeticResult: fn display(&self) -> String
arithmetic_result.rs: struct ArithmeticResult
boundary_outcome.rs: enum BoundaryOutcome<Value> { Completed(Value), Reset }
boundary_outcome.rs: impl BoundaryOutcome<Value>: fn unwrap_or_reset(self, fallback: Value) -> Value
lib.rs: use arithmetic_error::ArithmeticError
lib.rs: use arithmetic_query::ArithmeticQuery
lib.rs: use arithmetic_result::ArithmeticResult
lib.rs: use boundary_outcome::BoundaryOutcome
lib.rs: use painted_image::PaintedImage
lib.rs: use panic_boundary::PanicBoundary
lib.rs: use shadow_nine_patch::ShadowNinePatch
lib.rs: use shell_image::ShellImage
lib.rs: use title_bar_layout::TitleBarLayout
lib.rs: use title_bar_painter::TitleBarPainter
lib.rs: use title_bar_part::TitleBarPart
painted_image.rs: impl PaintedImage: fn image(&self) -> &ShellImage
painted_image.rs: impl PaintedImage: fn insets(&self) ->(u32, u32, u32, u32)
painted_image.rs: struct PaintedImage
panic_boundary.rs: impl PanicBoundary: fn new(widget_name: &str) -> Self
panic_boundary.rs: impl PanicBoundary: fn reset_count(&self) -> u32
panic_boundary.rs: impl PanicBoundary: fn run<Value>(&mut self, operation: impl FnOnce() -> Value + UnwindSafe,) -> BoundaryOutcome<Value>
panic_boundary.rs: struct PanicBoundary
shadow_nine_patch.rs: impl ShadowNinePatch: fn paint(&self) -> PaintedImage
shadow_nine_patch.rs: struct ShadowNinePatch
shell_image.rs: impl ShellImage: fn height(&self) -> u32
shell_image.rs: impl ShellImage: fn rgba(&self) -> &[u8]
shell_image.rs: impl ShellImage: fn width(&self) -> u32
shell_image.rs: struct ShellImage
title_bar_layout.rs: impl TitleBarLayout: fn button_bounds(&self, part: TitleBarPart) -> Option<(i32, i32, u32, u32)>
title_bar_layout.rs: impl TitleBarLayout: fn part_at(&self, horizontal: i32, vertical: i32) -> Option<TitleBarPart>
title_bar_layout.rs: impl TitleBarLayout: fn title_bounds(&self) ->(i32, i32, u32, u32)
title_bar_layout.rs: struct TitleBarLayout
title_bar_painter.rs: impl TitleBarPainter: fn paint(layout: &TitleBarLayout) -> ShellImage
title_bar_painter.rs: impl TitleBarPainter: fn paint_with_title(layout: &TitleBarLayout, title: &str) -> ShellImage
title_bar_painter.rs: struct TitleBarPainter
title_bar_part.rs: enum TitleBarPart { DragArea, Minimize, Maximize, Close }
```

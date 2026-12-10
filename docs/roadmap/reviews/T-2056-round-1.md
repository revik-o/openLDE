approve

follow-up:
1. crates/shell_interface/tests/arithmetic.rs:197 breaks DRY: `negative_exponent_is_allowed` repeats the actual/expected/assert body of `evaluates_precedence_parentheses_and_unary_minus` (lines 89-93); a shared `assert_shown(cases)` helper would serve both tables. Too short for jscpd, so it does not block.

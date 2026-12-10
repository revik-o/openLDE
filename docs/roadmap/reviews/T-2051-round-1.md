approve

follow-up:
1. Q-0053 (`2^-1`) is still unanswered and no test pins either answer; the code follows A (`0.5`). Once the lead answers, a test in `crates/shell_interface/tests/arithmetic.rs` should fix the chosen behaviour.
2. Brief note "far below a millisecond for 100 characters" has no test. The reviewer measured 5.6 µs per `from_text`, `evaluate` and `display` for a 96 character expression in a release build; a benchmark or timing test would guard it.
3. crates/shell_interface/src/arithmetic_token.rs:15 and :22: `trim_start` skips any Unicode whitespace, so `2\t*\n4` is `8`, but the brief's rule names spaces only. The search line is single-line, so this is reached only by pasted text; harmless, but the crate page or the brief should say which it is.

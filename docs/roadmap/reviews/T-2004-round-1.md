changes required:

1. crates/configuration/src/configuration_parser.rs:29 breaks the brief clause "A problem never stops loading: the offending key keeps its default". A user who forgets the quotes in `theme = dark` makes a TOML syntax error. `DeTable::parse` then returns `Err`, and every key in the file goes back to its default: a `layout = "de"` on another line is lost, and so is `auto_hide = false`. Only the offending line should be lost. toml 1.2.3 has `DeTable::parse_recoverable(text) -> (Spanned<DeTable>, Vec<Error>)`. Report each error as a `Syntax` problem with its line, and read the recovered table through `read_root` as usual. The crate page sentence "a document that does not parse becomes one Syntax problem with all defaults" in docs/architecture/crates/configuration.md must change with it. A regression test (a syntax error on one line while the other keys still load) belongs to the test author.

follow-up:

1. crates/configuration/src/configuration.rs:43 and crates/configuration/src/configuration_parser.rs:46, DRY: `with_problems` and `ConfigurationParser::finish` build the same `LoadedConfiguration` from a configuration and a problem list. One constructor on `LoadedConfiguration` would serve both.
2. crates/configuration/src/configuration_parser.rs:16, single source of truth: `SECTIONS` repeats the section names that the match in `apply` already spells out. Adding a section means editing both places.

approve

follow-up:
1. docs/roadmap/briefs/T-1102.md:13 brief clause "Public interface" lists `Flag::is_enabled`, but `Flag` and the method are `pub(crate)` (crates/input/src/flag.rs:2 and :19), so the crate's public interface did not change and the crate page rightly stayed as it was. Briefs should list only `pub` items under "Public interface".

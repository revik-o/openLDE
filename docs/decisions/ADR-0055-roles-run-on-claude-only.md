# ADR-0055: Roles run on Claude models only while the human says so

Date: 2026-12-22 · Status: accepted (the human, 2026-12-20: "Codex and Agy are not available for
now ... use only Claude's agents"); amends the vendor parts of ADR-0009 and ADR-0010

## Context
ADR-0009 runs the Google models through the Antigravity CLI (`agy`) and ADR-0010 sets a roster of
nine models from three vendors; `.agents/roles.toml` lists `agy` or `codex` first for some roles.
On 2026-12-20 the human said Codex and Antigravity are not available and asked for Claude agents
only. Until now that direction lived only in the journal (`docs/state/journal/2026-12-20.md`) and
in the untracked `.tools/vendor_limits.json`; the M1 architecture review (T-1065, "Across
records" 3) found no record of it.

## Decision
- While the direction stands, every role runs on a Claude model: the lead and the reviewer on
  Claude Opus, the test author, the implementer and the researcher on Claude Sonnet. Claude Opus
  reviewing Claude Sonnet is the same-vendor review the human allowed in Q-0028 (B).
- The lead starts every role with an explicit `--candidate claude:<model>`
  (`.tools/lead/claude_pipeline.sh`), so `roles.toml`'s first candidate is never used.
  `.tools/vendor_limits.json` keeps the other vendors off for any run started without one.
- `.agents/roles.toml` and ADR-0009 and ADR-0010 stay as they are: they describe the roster to
  return to when the human lifts the direction, which needs no other change.

## Consequences
No cross-vendor review happens while this holds; the reviewer bar (Q-0019) and the check script
carry the weight. A fresh session reads this record rather than the journal to learn which
vendors may run. When the human lifts the direction, this record is marked superseded and the
`--candidate` pins are dropped.

## Alternatives
Edit `roles.toml` to list only Claude: loses the roster and must be undone later; the explicit
candidate gives the same effect without touching it.

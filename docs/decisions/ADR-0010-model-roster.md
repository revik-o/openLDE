# ADR-0010: Model roster with GPT-6.2 Sol for the big OpenAI tier

Date: 2026-12-04 · Status: accepted

## Context
Codex's catalogue marks GPT-6.1 Sol as previous generation. See research/models.md.

## Decision
Big: claude-opus-5-5, gpt-6.2-sol, gemini-4-carbon-high. Mid: claude-sonnet-5-5, gpt-6.1-terra, gemini-4-neon-high. Small: claude-haiku-5-5, gpt-6-luna, gemini-4-hydrogen-high. `implementer_big` uses the big tier for the escalation step. The vendor is derived from the model id. Sessions are bounded by `--max-budget-usd` (Claude), timeouts and role budgets instead of `--max-turns`, which Claude Code no longer lists.

## Consequences
Routing data in `tasks.json` decides changes after M1.

## Alternatives
Keep gpt-6.1-sol: an older model of the same class for no benefit.

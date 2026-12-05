# Models per vendor and tier

Date: 2026-12-04 · Author: lead (claude-opus-5-5)

## Question
Which models does each tool offer today, and which should play each tier?

## Answer
The plan's roster holds with one update: OpenAI's catalogue now calls GPT-6.1 Sol "previous
generation" and offers GPT-6.2 Sol as its current Sol model, so the big OpenAI tier uses
`gpt-6.2-sol`. Antigravity encodes the reasoning effort in the model id.

## Evidence
- `codex debug models` (Codex 0.174.0):
  `gpt-6.2-sol` "Fast, go-to model for coding and everyday work", `gpt-6.2-astra` "Our most
  capable model for complex coding and professional work", `gpt-6.1-terra` "Efficient model that
  excels at visual understanding and computer use", `gpt-6.1-sol` "Previous generation model",
  `gpt-6-luna` "Fast and affordable model for easier tasks". Reasoning levels low to ultra
  (Luna up to max).
- `agy models` (Antigravity 1.5.24): `gemini-4-carbon-{low,medium,high}`,
  `gemini-4-neon-{low,medium,high,xhigh}`, `gemini-4-hydrogen-{low,medium,high,xhigh}`,
  orchestrators, and `claude-opus-5-5-*` and `claude-sonnet-5-5-*` through Antigravity.
- Claude Code accepted `claude-haiku-5-5` in the canary run; `claude-opus-5-5` runs this
  session; `claude-sonnet-5-5` is the documented mid model.
- `agy usage` on 2026-12-04: Gemini weekly limit 58 % remaining, Claude and GPT through
  Antigravity 50 % remaining.

| Tier | Anthropic (claude) | OpenAI (codex) | Google (agy) |
| --- | --- | --- | --- |
| Big | claude-opus-5-5 | gpt-6.2-sol | gemini-4-carbon-high |
| Mid | claude-sonnet-5-5 | gpt-6.1-terra | gemini-4-neon-high |
| Small | claude-haiku-5-5 | gpt-6-luna | gemini-4-hydrogen-high |

## Risks and unknowns
- Antigravity also serves Claude models; `run_role` derives the vendor from the model id, so a
  Claude model through agy still counts as Anthropic for the cross-vendor reviewer rule.
- GPT-6.2 Astra exists above Sol; it is not in the roster and could serve the escalation step.

## Recommendation
Use the table above in `.agents/roles.toml` (done), recorded in
[ADR-0010](../decisions/ADR-0010-model-roster.md); revisit when routing data from M1 exists.

## 2026-12-05: Gemini 4 Hydrogen writes the Google side's code

The human reports that Gemini 4 Hydrogen (through `agy`) writes good code and asked to use it
for code generation. The Google candidate of every implementer tier is now Hydrogen:
`gemini-4-hydrogen-high` for `implementer` and `implementer_small`, `gemini-4-hydrogen-xhigh`
for `implementer_big`. Reviews, research and the lead keep Carbon and Neon. Not yet measured
here: Gemini's quota is exhausted until about 2026-12-10.

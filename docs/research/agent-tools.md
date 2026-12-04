# Agent tools: instructions, skills, hooks and headless runs

Date: 2026-12-04 · Author: lead (claude-opus-5-5)

## Question
How do the three agent CLIs on this machine load `AGENTS.md`, the skills and the hooks, and how
does each run unattended?

## Answer
All three load `AGENTS.md`, the skills in `.agents/skills/` and the session-start hook, verified
by `scripts/check_agent_tools`. The Google vendor runs through the Antigravity CLI (`agy`)
instead of Gemini CLI, which is not installed; `agy` reads `.agents/` natively. Each tool's
pre-tool hook was observed receiving real edit calls with the file path parsed correctly.

## Evidence

Versions: Claude Code 2.1.337, Codex CLI 0.174.0, Antigravity CLI 1.5.24; `gemini` is not on
PATH.

`scripts/check_agent_tools` on 2026-12-04 (cheapest model of each vendor, told not to read
files or run tools):

| Tool | Run | AGENTS.md canary | Skills | Session start hook |
| --- | --- | --- | --- | --- |
| claude | ran | yes | yes | yes |
| codex | ran | yes | yes | yes |
| agy | ran | yes | yes | yes |

Pre-tool hook wiring, observed with `OPENLDE_HOOK_LOG` while each tool created a file under
`target/hook_probe/`:

| Tool | Tool name the hook saw | Path field |
| --- | --- | --- |
| claude | `Write` | `tool_input.file_path` |
| codex | `apply_patch` (and `Bash` for shell) | `*** Add File:` line in `tool_input.command` |
| agy | `write_file` | `toolCall.args.Path` |

Decision logic is covered by 42 cases in `.agents/hooks/guard_cases.jsonl`, run by
`scripts/test_guards` inside `scripts/check`.

| | Claude Code | Codex | Antigravity (`agy`) |
| --- | --- | --- | --- |
| Instructions | `AGENTS.md` when no CLAUDE.md exists | `AGENTS.md` natively | `AGENTS.md` natively, reads YAML front matter `description` |
| Skills | `.claude/skills`, a symlink to `../.agents/skills` | `.agents/skills` natively | `.agents/skills` natively |
| Hooks file | `.claude/settings.json` | `.codex/hooks.json`, needs hook trust or `--dangerously-bypass-hook-trust` | `.agents/hooks.json`, named hook groups |
| Block a tool | exit 2, reason on stderr | exit 2, reason on stderr | stdout `{"decision": "deny", "reason": ...}` |
| Session context | stdout | stdout | `{"injectSteps": [{"systemMessage": {"systemMessage": ...}}]}` |
| Keep working at stop | exit 2; input has `stop_hook_active` | exit 2; input has `stop_hook_active` | `{"decision": "continue"}`; input has `continuation_active` |
| Pre-compaction event | `PreCompact` | `PreCompact` | none found |
| Headless | `claude -p --model --effort --output-format json --permission-mode acceptEdits --max-budget-usd` | `codex -a never exec -C <repo> -s workspace-write -m <model> -c model_reasoning_effort=... --json` | `agy -p --model <model-with-effort> --output-format json --dangerously-skip-permissions` |
| Cost or usage | `total_cost_usd`, `usage` in the JSON result | `usage` in the `turn.completed` event | not yet seen |

- Claude Code 2.1.337 no longer lists `--max-turns` in `claude --help`; `--max-budget-usd`
  bounds a session instead.
- The hooks formats for Codex and agy were first described by the tools themselves in
  headless sessions, then confirmed by the wiring probe above; the agy changelog
  (`agy changelog`) documents `.agents/hooks.json`, `run_command`, `edit_file`, `write_file`,
  `continuation_active` and `injectSteps`.
- Codex followed `resume-session` strictly: given a dirty tree without a baton it refused to
  start, as the protocol says.
- This Claude Code session picked up the project's skills and hooks while running; the guard
  then blocked two of its own commands, one rightly (an unresolvable `$VARIABLE` delete) and
  one false positive that led to quote-aware redirect parsing.

## Risks and unknowns
- agy has no pre-compaction hook, so its journal checkpoints rely on the agent following
  `close-session`.
- agy's JSON output fields for cost are unverified; `run_role` records `usage` if present.
- Codex hooks fail open on errors (its documentation says so); `scripts/guard_role_result`
  checks the result after every role, which does not depend on hooks.

## Recommendation
Accepted as [ADR-0009](../decisions/ADR-0009-google-vendor-through-antigravity.md). Rerun
`scripts/check_agent_tools` after every CLI upgrade.

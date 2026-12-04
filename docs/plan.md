# Linux DE: plan for a fully AI-built desktop

Dec 3, 2026 · @Oleg

## Verdict: yes, if you stay product owner and hardware tester

An AI agent team can build this DE from an empty folder, but not with zero human input. Plan for months of agent work and about an hour of your time at each milestone (my estimate).

- **It has been done at a smaller scale.** [DriftWM](https://github.com/malbiruk/driftwm), a trackpad-first compositor built on Smithay, says it was primarily built with AI.
- **Agents can do alone:** research, architecture decisions, code, unit tests, end-to-end tests in a virtual machine, documentation, the task tracker and releases.
- **Only you can do:** judge how gestures, latency and splash timing feel on real hardware; reproduce GPU and driver bugs on your laptop; break ties between two reasonable designs; approve spending.
- **What makes it work:** rules enforced by tools instead of prompts, memory kept in files instead of in the model, and small tasks that each start from a failing test.

## Monolithic architecture: yes, with firewalls inside the process

I agree with the monolith: the compositor, dock, start menu, popups, splash and overview run in one process. What makes it safe is one rule: the compositor thread never waits for anything.

&#91;embedded content: process and thread layout · 1 process, 3 thread groups\]

- **Why it is faster.** The dock and menus are drawn in the same frame as the windows. There is no second process, no client round trip and no buffer copy, and one font and icon cache serves everything. Splash screens get simple because the launcher and the window list share memory.
- **The real risk.** A crash takes every app with it. GNOME Shell is built this way, and a [Launchpad bug report](https://bugs.edge.launchpad.net/bugs/2026630) records that a shell crash on Wayland terminates all graphical apps in the session.
- **Firewall 1: threads.** All D-Bus, disk and network work runs on a separate tokio runtime, one supervised task per service. A panic restarts that task while the desktop keeps running.
- **Firewall 2: panic boundaries around UI code.** Dock and menu layout code runs inside `std::panic::catch_unwind`. On a panic the widget resets to an empty state and logs the error. Code that changes Smithay state never runs inside these boundaries. This needs `panic = "unwind"`, so the release profile must not switch to abort.
- **Firewall 3: no unsafe code.** The workspace sets `unsafe_code = "forbid"`, so Smithay and the system libraries hold all unsafe parts. A crate that truly needs it later gets its own small crate and a recorded decision.
- **Outside the process:** apps, xwayland-satellite, the xdg-desktop-portal backend (a second binary from the same repo, because the portal service calls it over D-Bus) and the settings app (its own repo).
- **Startup, honestly.** One process helps, but most startup time goes to GPU setup, font scanning, the icon theme and reading desktop files. So the DE draws wallpaper and dock first, loads the rest on the worker pool and keeps caches on disk. Suggested target, to be measured: first frame under 300 ms after login.

## Dock and shell UI: inside the compositor, painted as textures

Yes, write the dock inside the DE. Smithay composites it in the same frame as the windows either way; the only open choice is what paints the dock's pixels, and a short spike in milestone 2 decides it.

| Option | How it paints | Strengths | Costs |
| --- | --- | --- | --- |
| iced inside the compositor | iced lays out widgets and its software renderer paints into pixels; the compositor uploads them as a texture and repaints only damaged areas. iced can already render without a window ([iced renderer source](https://docs.iced.rs/src/iced_renderer/lib.rs.html)) | Text input, scrolling, focus and theming exist; models know iced well; same toolkit the settings app can use | iced's event loop must be bridged to calloop; CPU painting cost grows with surface size |
| Own small UI kit | taffy for layout, cosmic-text for text, resvg for SVG icons, Smithay solid-colour and texture elements for drawing | Smallest and fastest; matches the Figma tokens exactly | Every widget is yours, including the text field and input-method support for start-menu search |

- **Default bet: iced inside the compositor.** Less code for the agents to write and review. The spike builds the dock both ways in about two days each and keeps the winner on memory, CPU per frame and click-to-popup time.
- **Design tokens become code.** The Light and Dark colour variables, spacing, radii and text styles from the Figma exports in app-refs/ become one `theme` crate. Dark mode switches the token set and announces the colour scheme to apps through the settings portal.
- **The dock reads compositor state directly.** Running apps come from the window list and pinned apps from the config, so no taskbar protocol is needed inside the process.
- **Each shell surface is its own layer** in the render list, with its own damage tracking, and repaints only when its state changes.
- **Later milestone: accessibility.** UI drawn by the compositor is invisible to screen readers until it is exposed through AccessKit; plan it as its own task rather than an afterthought.

## Repository layout

One Cargo workspace holds the whole DE; the settings app lives in a second repository, `linux-de-settings`, and talks to the DE only through a versioned D-Bus API. `linux-de` is a working name the agent can rename in milestone 0.

```text
linux-de/
├── AGENTS.md                  rules, commands, where state lives: the one file every agent reads
├── app-refs/                  your Figma exports: canvases, icons, tokens (read-only for agents)
├── .agents/                   everything agents use, the same for every vendor
│   ├── roles/                 one prompt per role
│   ├── roles.toml             which tool and model plays each role, with fallbacks
│   ├── skills/                one folder per skill, each with SKILL.md
│   └── hooks/                 scripts that every tool's hooks call
├── .claude/ .codex/ .gemini/  thin adapters that point each tool at .agents/
├── Cargo.toml                 workspace, shared lints and release profile
├── clippy.toml  rustfmt.toml  deny.toml
├── REUSE.toml   LICENSES/     licence for every file, without header comments
├── crates/
│   ├── session/               the binary: starts and supervises everything
│   ├── compositor/            Smithay state, protocols, outputs, rendering
│   ├── window_management/     floating windows, workspaces, overview layout
│   ├── input/                 keyboard, pointer, touchpad gestures
│   ├── shell_interface/       dock, start menu, popups, splash, notifications, lock screen
│   ├── application_launch/    desktop files, launching, splash matching
│   ├── system_services/       D-Bus integrations on the services runtime
│   ├── theme/                 design tokens from app-refs/, light and dark
│   ├── configuration/         config files, defaults, live reload
│   ├── portal_backend/        second binary: xdg-desktop-portal backend
│   └── end_to_end_testing/    test driver for nested and virtual-machine runs
├── tools/code_style_check/    custom checks the linters cannot do
├── tests/scenarios/           end-to-end scenarios
├── scripts/                   check, run_role, sync adapters, nested and VM runs, agent loop
└── docs/
    ├── plan.md                this plan, exported from this doc
    ├── architecture/          overview, diagrams, one page per crate
    ├── decisions/             ADR-0001-title.md, one per decision
    ├── research/              notes with their sources
    ├── roadmap/tasks.json     every task, its milestone, tests and status
    ├── roadmap/briefs/        one contract per task
    ├── state/CURRENT.md       the baton between sessions
    ├── state/QUESTIONS.md     questions waiting for you
    ├── state/journal/         one append-only file per day
    └── testing/manual/        checklists and your reports
```

- **One instruction file, no CLAUDE.md.** Codex reads `AGENTS.md` natively ([Codex docs](https://developers.openai.com/codex/concepts/customization)). Claude Code reads it when no CLAUDE.md exists, though its first session after an install or upgrade may not ([details](https://devops.com/claude-code-adds-agents-md-fallback-cutting-instruction-file-sprawl/)). Gemini CLI reads it once `.gemini/settings.json` names it as the context file ([AGENTS.md for Gemini CLI](https://www.mintlify.com/agentsmd/agents.md/compatibility/gemini-cli)). To be safe, `run_role` tells every session to read it first, and a canary line in it lets `scripts/check_agent_tools` catch a tool that skipped it.
- **Skills live in `.agents/skills/`.** Codex and Gemini CLI read that folder natively ([Codex docs](https://developers.openai.com/codex/concepts/customization), [Gemini CLI skills](https://geminicli.com/docs/cli/skills/)). Claude Code still reads only `.claude/skills/` ([open request](https://github.com/anthropics/claude-code/issues/31005)), so its adapter holds a symlink to `.agents/skills/`, the usual workaround.
- **`app-refs/` is the visual source of truth.** You put the Figma exports there; the `theme` crate takes its tokens from it, the QA agent compares screenshots with it, and the guards stop agents from changing it. Most useful contents, my suggestion: every canvas as PNG in light and dark, the variables as JSON, icons as SVG.
- **The task list is JSON, the notes are Markdown.** Anthropic found models are less likely to wrongly rewrite JSON than Markdown, so status lives in `tasks.json` and the reasoning in the journal ([Anthropic](https://www.anthropic.com/research/effective-harnesses-for-long-running-agents)).
- **Crate boundaries are enforced.** A check in `tools/` compares `cargo metadata` with an allowed dependency graph, for example `shell_interface` may use `theme` but never `system_services` directly.

## Your code rules become automatic checks

A rule written only in a prompt fades after a few hundred tasks; a check that fails the build does not. Every rule below runs on every change, and the reviewer agent judges only what a tool cannot.

| Rule | Automatic check (fails the build) | Reviewer agent judges |
| --- | --- | --- |
| No comments | `code_style_check` runs the Rust lexer (`ra_ap_rustc_lexer`) over every `.rs` file and fails on any comment, including doc comments and `#[doc]` attributes | Nothing left to judge |
| Full names, no paths | Clippy `min_ident_chars`, `absolute_paths` and `wildcard_imports`; `code_style_check` parses every definition with `syn`, splits names into words and fails on a denylist (`cfg`, `ctx`, `mgr`, `btn`, `idx`, `tmp`, `msg`, `evt`, `wm`...) | Whether a name says what the thing is |
| DRY | A duplicate detector over the whole workspace: [jscpd](https://jscpd.dev) for copied tokens, plus an AST-based one (cargo-dupes or similarity-rs) for copies with renamed variables | Whether an existing helper should have been used |
| KISS | Clippy `cognitive_complexity`, `too_many_lines`, `excessive_nesting`, `type_complexity` with tight limits in `clippy.toml` | Simplest design that passes the tests; no code "for later" |
| Single responsibility | Files over 300 lines fail; one main public type per file; the crate dependency rules from the layout section | One reason to change per module |
| Builder style | Clippy `too_many_arguments` set to 3, so anything bigger becomes a builder; structs with 3+ fields derive one with [bon](https://docs.rs/crate/bon/latest) | Call sites read `Type::builder().field(value).build()` |
| Chain style | Clippy lints that turn index loops into iterator chains (`needless_range_loop`, `manual_filter_map`, `manual_find`); `needless_for_each` stays off because it pushes the other way | Events handled as a subscription followed by stream operators |

- **Naming:** names spelled out in full English words, `window_manager` and never `wm`. An allow list keeps the names Rust conventions require (`new`, `len`, `iter`) and domain words (`wayland`, `xdg`, `dbus`, `drm`). Suggested starting limits, tuned in milestone 0: 40 lines per function, complexity 10, 3 parameters, 300 lines per file.
- **No paths in code, as you clarified.** Every item is imported with `use` and written by its own name: `HashMap`, never `std::collections::HashMap`. Clippy's `absolute_paths` ([lint list](https://rust-lang.github.io/rust-clippy/stable/index.html)) with its limit lowered to one segment and `wildcard_imports` enforce it, and `code_style_check` also rejects module-qualified calls such as `mem::take`. When two imports share a name, one gets a descriptive alias: `use std::fmt::Result as FormatResult`.
- **Safety lints suited to a monolith.** `unwrap_used`, `expect_used`, `panic`, `indexing_slicing` and `unsafe_code` are errors outside tests, so a bad value in the dock cannot take down every app.
- **Licence without header comments.** The usual GPL notice at the top of each file is a comment. Instead, `REUSE.toml` declares the licence for whole folders ([REUSE specification 3.2](https://reuse.software/spec-3.2/)) and `reuse lint` checks it.
- **Docs and to-dos live outside the code.** Each crate has a page in `docs/architecture/crates/`; a change to a `pub` signature fails unless that page changes in the same commit. Unfinished work becomes a task in `tasks.json`, never a TODO.
- **Agents cannot loosen the rules that judge them.** `clippy.toml`, the lint table in `Cargo.toml`, `tools/code_style_check` and `AGENTS.md` are protected, like app-refs/, by run\_role and the hooks. An inline exception needs `#[expect(lint, reason = "...")]` (clippy `allow_attributes_without_reason`) and the reviewer's approval.
- **One command runs everything, fastest first:** rustfmt, `code_style_check`, clippy, unit tests, duplicate check, then a short nested smoke test. The same command runs when an agent tries to finish, in CI and before every merge.

## Agent team: three vendors, big models plan and judge, smaller ones write code

Models from Anthropic, OpenAI and Google share the work by tier, and any model of the right tier can play a role. Each role runs as its own headless CLI process, so it starts with a clean context and hands back a short result.

| Tier | Claude, in Claude Code | OpenAI, in Codex | Google, in Gemini CLI | Plays |
| --- | --- | --- | --- | --- |
| Big | Opus 5.5 | GPT-6.1 Sol | Gemini 4 Carbon | Lead, reviewer |
| Mid | Sonnet 5.5 | GPT-6.1 Terra | Gemini 4 Neon | Implementer, test author, researcher, QA tester |
| Small | Haiku 5.5 | GPT-6 Luna | Gemini 4 Hydrogen | Mechanical edits, doc writer |

OpenAI ranks its classes Luna, Terra, Sol and Astra from smallest to largest ([9to5Mac](https://9to5mac.com/2026/10/26/openai-upgrades-chatgpt-and-codex-with-new-gpt-6-1-terra-model/)). I found no 6.1 release of Luna, so the table uses [GPT-6 Luna](https://developers.openai.com/api/docs/models/gpt-6-luna.md). Google itself pairs Carbon or Neon for planning with Hydrogen for execution ([The Batch](https://www.deeplearning.ai/the-batch/carbon-hydrogen-neon-oh-my/)).

| Role | Tier | Does | Never does |
| --- | --- | --- | --- |
| Lead | Big | Picks the next task, writes its brief and interfaces, records decisions, merges, keeps the state files current | Writes routine code |
| Researcher | Mid | Reads crate docs, protocol specs and the niri and COSMIC sources; writes a note with links to `docs/research/` | Changes code |
| Test author | Mid | Turns the brief into failing tests before any code exists | Writes production code |
| Implementer | Mid; small for mechanical tasks | Makes the failing tests pass, touching only the files the brief lists | Edits tests, rule files, `app-refs/` or files outside the brief |
| Reviewer | Big, from another vendor than the implementer | Reads the brief, the diff and the rules; answers "approve" or a numbered list of required changes | Sees the implementer's reasoning, or fixes code itself |
| QA tester | Mid | Runs scenarios in the virtual machine, reads the screenshots like a manual tester, compares them with `app-refs/`, files bugs as tasks | Fixes what it finds |
| Doc writer | Small | Updates crate pages, the user guide and the changelog after each merge | Changes code |

- **The judge never shares the maker's vendor.** Anthropic found that agents tend to praise their own work and that a separate evaluator is easier to make skeptical, though an untuned QA agent still flagged real problems and then approved anyway ([Anthropic](https://anthropic.com/engineering/harness-design-long-running-apps)). So the reviewer gets a strict checklist, examples of rejected diffs and hard pass or fail limits, and it comes from another vendor so it does not share the implementer's habits (my recommendation).
- **The brief is a contract.** In that harness the builder and the evaluator agreed on what "done" means before any code was written. Here the brief plus its failing tests is that agreement, and the reviewer judges against it.
- **Escalation ladder.** The implementer fails twice, so the lead splits the task. It still fails, so a big model implements it. It still fails, so the task is marked blocked, a question goes to you and work moves to the next task.
- **Routing follows evidence.** `tasks.json` records the vendor, model, attempts and review rounds for every task. After M1, the lead routes each type of task to the cheapest model that passes review on the first try.
- **No vendor is a single point of failure.** When a tool hits its usage limit, `run_role` gives the role to the next model of the same tier. Every session starts from the files, so any big model can lead a session.
- **Parallel work comes later.** Start with one implementer. Once the loop is stable, run up to three in separate git worktrees on tasks in different crates, one per vendor, and let the lead merge them one at a time.

## Agent folder: AGENTS.md and .agents/, shared by every tool

Everything agents read lives in `AGENTS.md` and `.agents/`, written once for all three vendors; each tool keeps only a thin adapter that points it there. Milestone 0 builds this before any DE code. Only the lead changes it, and rule changes need your approval.

**AGENTS.md** loads into every session of every tool, so it stays under about 150 lines and points to skills for detail:

```markdown
# linux-de agent instructions
## Mission             one paragraph and links to docs/plan.md and app-refs/
## Code rules          your rules, the builder and chain style, the checks that enforce them
## Commands            scripts/check, scripts/test, scripts/run_nested, scripts/run_vm_scenario <name>
## State               where the baton, tasks, briefs, journal, decisions and research live
## Session protocol    start, during, end, crash recovery
## Definition of done  checks green, reviewer approved, crate page updated, state files updated, one commit
## Asking the human    add to docs/state/QUESTIONS.md, then continue with another task
## Never               force-push, rewrite history, edit protected files or app-refs/, add a dependency outside the licence allow list
## Canary              AGENTS-LOADED-7F3A
```

**Roles** are plain Markdown prompts in `.agents/roles/`, one per role in the team table. `.agents/roles.toml` says which models may play each one, in order of preference:

```toml
[implementer]
prompt = ".agents/roles/implementer.md"
candidates = ["codex:gpt-6.1-terra", "claude:sonnet", "gemini:gemini-4-neon"]

[reviewer]
prompt = ".agents/roles/reviewer.md"
candidates = ["claude:opus", "codex:gpt-6.1-sol", "gemini:gemini-4-carbon"]
vendor_differs_from = "implementer"
```

`scripts/run_role <role> <task>` starts the first available candidate headless, through `claude -p`, `codex exec` ([Codex non-interactive mode](https://developers.openai.com/codex/noninteractive/)) or `gemini -p`, with the role prompt and the brief. When a vendor is at its usage limit, it moves to the next candidate.

**Skills** live in `.agents/skills/<name>/SKILL.md`, in the Agent Skills format all three tools read:

| Skill | Used by | Contains |
| --- | --- | --- |
| `resume-session`, `close-session` | everyone | the start and end protocols from the next section |
| `plan-task` | lead | brief template: goal, allowed files, interfaces, acceptance tests, manual check |
| `write-failing-test` | test author | test layout and naming, property tests, scenario format |
| `implement-task` | implementer | the change-and-check loop, builder and chain examples, how to report "blocked" |
| `review-change` | reviewer | a checklist per rule, rejected-diff examples, the answer format |
| `smithay-patterns` | lead, implementer | adding a protocol, render elements, damage tracking, with links to Smithay docs and niri code |
| `shell-ui-patterns` | implementer | adding a widget or popup with theme tokens |
| `vm-scenario` | QA tester | writing and running a scenario, comparing screenshots with `app-refs/` |
| `research-note`, `write-decision` | researcher, lead | templates with sources and dates |
| `manual-test-request` | lead | checklist template for you |

**Guards live in `run_role`, so they hold for every vendor.** After each role finishes, it runs `scripts/check` and rejects the result if a test, a protected file or anything in `app-refs/` changed, or if the baton is older than the last commit.

**Hooks add the same guards inside a session.** The scripts live once in `.agents/hooks/`, and each adapter registers them for the events its tool has, such as Claude Code's SessionStart, PreToolUse, PreCompact and Stop ([hooks guide](https://code.claude.com/docs/en/hooks-guide)):

| Moment | Script does |
| --- | --- |
| Session start, also after compaction | prints the baton, `git status`, the last 10 commits and any failing check |
| Before a file edit | blocks protected files, `app-refs/`, and tests for implementers |
| Before a shell command | blocks force-push, history rewrites and deletes outside the repo |
| Before compaction | appends the task, step and a diff summary to today's journal |

**Adapters** are generated from `.agents/` by `scripts/sync_agent_adapters`, so nothing is written twice:

- `.claude/`: `settings.json` with hooks and permissions, and `skills` as a symlink to `../.agents/skills`.
- `.codex/`: `config.toml` with sandbox and approval settings, and `hooks.json`.
- `.gemini/`: `settings.json` with `"context": {"fileName": "AGENTS.md"}`, hooks and tool permissions.

Each adapter allows `cargo`, `git`, `scripts/` and QEMU without prompts and denies file access outside the repo, so unattended sessions never stall on a question.

## Memory and resume: state lives in files, not in the model

Each session starts with no memory of the last one. Anthropic's harness for long-running agents bridged sessions with a progress log, a JSON feature list, git commits and a basic test at the start of every session ([Anthropic](https://www.anthropic.com/research/effective-harnesses-for-long-running-agents)). This plan uses the same idea.

| File | Holds | Written by |
| --- | --- | --- |
| `docs/state/CURRENT.md` | The baton: task, branch, step, last green commit, exact next action, blockers | Whoever finishes a step |
| `docs/roadmap/tasks.json` | Every task: status, dependencies, acceptance tests, vendor and model, attempts, review rounds | The lead; other agents change only `status` |
| `docs/roadmap/briefs/T-0123.md` | The contract for one task | The lead |
| `docs/state/journal/2026-12-03.md` | Append-only log of what was tried, what failed and why | Every agent |
| `docs/decisions/`, `docs/research/` | Why things are the way they are, with sources | Lead, researcher |
| Git history | The ground truth: one commit per green step | Every agent |

Example baton:

```markdown
Task: T-0123 Three-finger horizontal swipe switches workspace
Branch: task/T-0123-workspace-swipe
Step: 3 of 4, gesture progress moves the workspace strip
Last green commit: 4f2a9c1
Next action: make scenario workspace_swipe pass; frame 12 shows offset 0, expected 480
Blockers: none
Updated: 2026-12-03 18:40 UTC by implementer
```

1. **Start.** Read the baton, `git status` and the last 20 commits, then run the smoke check. If anything is red, fixing it comes first.
2. **During.** Commit after every green step, and rewrite the baton at each step boundary before starting the next step.
3. **Compaction.** A hook writes a checkpoint to the journal before the context is summarised; afterwards the session-start hook puts the baton back into context.
4. **End.** Checks green, or reset to the last green commit; update `tasks.json`, the baton and the journal; commit; exit. Anthropic found that fresh sessions mattered for some models while newer ones handled one long session with compaction ([Anthropic](https://anthropic.com/engineering/harness-design-long-running-apps)), so implementers get a fresh session per task and the lead may run longer.
5. **After a crash or timeout.** If the tree is dirty and the baton does not explain it, the next session moves the changes to a `rescue/<date>` branch and restarts the step from the last green commit. Unexplained work is never trusted.
6. **Tests only grow.** Anthropic's harness told agents that removing or editing tests is unacceptable. Here acceptance tests change only through a decision record you can see.

## Task loop: one task, two gates, then merge

Every task follows the same six steps, read clockwise from the top left. Nothing merges until both shaded gates pass, and anything that fails goes back to the implementer with the exact reason.

&#91;embedded content: task loop · 6 steps, 2 gates\]

- **What a brief contains:** a one-sentence goal, the files that may change, the public signatures to add (written as builder calls), the acceptance tests and the manual check, if any. A task that needs more than about 300 changed lines is split (my suggestion).
- **Implementer:** run the failing test, change code, run `scripts/check`, repeat; at most three attempts before reporting blocked.
- **Review:** at most two rounds of requested changes. After that the lead splits the task, takes it over or accepts it with a follow-up task.
- **Merge:** one squash commit per task (`T-0123: <title>`) with CI green; then the doc writer updates the crate page and the changelog.
- **Housekeeping:** after every 10 merged tasks, a DRY sweep turns the duplicate report into refactor tasks. At each milestone: an architecture review against the decision records, a dependency upgrade and a full performance run.

## Testing: automatic layers, an agent that tests like a person, and you on real hardware

| Layer | What it proves | When it runs |
| --- | --- | --- |
| Unit and property tests | Layout math, the gesture state machine, splash matching, desktop-file and config parsing | Every check |
| Snapshot tests | Dock, menus and popups rendered offscreen in light and dark, compared with approved images | Every check |
| Headless protocol tests | Real Wayland test clients against the headless backend: open a window, commit a first buffer, see the splash disappear | Every merge |
| Nested smoke test | The DE starts inside a host session, opens a terminal and quits cleanly | Every merge |
| Virtual machine scenarios | Boot on QEMU's virtual GPU; a virtual touchpad and keyboard created through uinput go through real libinput gesture handling; frames captured through the DE's own screen-capture protocol | Nightly and before every milestone |
| Performance budgets | Startup to first frame, frame time per scenario, memory after startup, time from input event to presented frame | Nightly; a regression above 10% fails |
| Fuzzing | Parsers for desktop files, config and protocol messages | Weekly |

- **Virtual touchpads are a proven technique.** libinput's own test suite creates virtual devices through uinput and replays events, and warns that they interfere with a running session and do not work in containers ([libinput test suite](https://wayland.freedesktop.org/libinput/doc/1.27.1/test-suite.html)). That is why gesture scenarios run inside the virtual machine.
- **Screenshots reuse a real feature.** The DE needs a screen-capture protocol anyway for screenshots and screen sharing (`ext-image-copy-capture`), so tests capture frames the same way instead of through a test-only hook.
- **The QA agent tests like a person.** It drives scenarios in the virtual machine, reads the screenshots and compares them with the Figma exports in app-refs/, in both themes. It also checks that actions really do something, because Anthropic saw a builder agent stub a feature: audio recording that only toggled a button ([Anthropic](https://anthropic.com/engineering/harness-design-long-running-apps)). Every bug it files carries a screenshot and the scenario that reproduces it.
- **Your manual tests cover what a virtual machine cannot:** gesture feel, latency on your touchpad, your GPU driver, several monitors, suspend and resume, battery life. The lead writes a checklist per milestone in `docs/testing/manual/`; you mark each line pass or fail with a note, and failures become tasks.
- **Where tests run.** Unit, snapshot, headless and nested tests run in CI on every merge. The virtual machine layer needs KVM, so it runs overnight on the agent machine or a small server.

## Milestones: what the agents deliver and what you check

Each milestone ends with a demo video recorded from the virtual machine scenarios and a short checklist for you, and the loop pauses until you approve. The times are my estimates of your effort, not the agents'.

| Milestone | Agents deliver | You check |
| --- | --- | --- |
| M0 Foundation | Agent folder, workspace, checks, CI, research notes, stack decisions, the full task list | Review the setup and the task list, 1 hour |
| M1 Compositor core | Smithay on DRM/KMS and libinput, windows with title bars and minimize, maximize and close buttons, focus, multi-output basics, damage tracking, direct scanout | Log into it on your laptop, open a terminal and a browser, 30 min |
| M2 Shell foundation | Theme tokens from app-refs/, the UI spike and its decision, dock with pinned and running apps, start menu with search, wallpaper, layer-shell for third-party bars | Compare with the Figma canvases and settle the UI choice if the spike is close, 1 hour |
| M3 Gestures and workspaces | Three- and four-finger swipes that follow your fingers 1:1, workspaces, overview of all windows, Alt+Tab, shortcuts; no other animations | Gesture feel on your touchpad, 30 min |
| M4 Launching and splash screens | Launch registry, activation tokens, systemd scopes, splash until the first frame, timeouts, X11 apps through xwayland-satellite | Launch the 20 apps you use most, Telegram first, 30 min |
| M5 System popups | Sound, Bluetooth, Wi-Fi, battery and power profiles, date and calendar, media controls, notifications, on-screen display, tray, desktop context menu: the Figma canvases | Use it as your daily desktop for a week |
| M6 Session essentials | Lock screen, idle and screen blanking, fractional scaling, several monitors, screenshots and screen sharing through the portal backend, input methods, accessibility basics | Monitors, suspend and resume, a video call with screen sharing, 1 hour |
| M7 Settings app (own repo, iced) | Displays, sound, network, Bluetooth, appearance, touchpad and power pages over the DE's D-Bus API; starts after M5, in parallel with M6 | Walk through every page, 1 hour |
| M8 Hardening and 1.0 | Crash-loop guard and safe mode, enforced performance budgets, fuzzing, packages, display-manager session file, user guide | Go or no-go for 1.0 |

- **Exit criteria live in `tasks.json`:** every task done, checks green, performance budgets met, your checklist passed, docs updated.
- **Scale:** my estimate is 300 to 600 tasks across all milestones, most of them one session each.
- **The settings app gets the same agent folder and rules** with its own task list. It depends only on the versioned D-Bus API, so the two repos never block each other.

## Kickoff: what you do on day one

1. **Prepare a machine just for the agents:** a virtual machine or spare computer with Rust, QEMU with KVM, git, and the Claude Code, Codex and Gemini CLIs, each signed in; none of your personal files or SSH keys; a GitHub token limited to the two repositories.
2. **Create the empty folder,** put this doc in it as `docs/plan.md`, exported as Markdown, and your Figma exports in `app-refs/`.
3. **Run milestone 0 interactively** in one of the CLIs with the prompt below, so you can watch the agent organisation take shape.
4. **After you approve milestone 0,** start the loop script. It runs one session per task until a STOP file appears.

Kickoff prompt:

```text
You are the lead engineer of linux-de, a Wayland desktop environment in Rust on Smithay, licensed GPL-3.0-only. The folder holds only docs/plan.md, the approved plan, and app-refs/, the Figma exports that define how the DE looks. Read the plan fully before doing anything else.

This session covers milestone 0 only:
1. Research: verify every crate, protocol, tool and model the plan names. Write notes with links in docs/research/ and record each stack decision in docs/decisions/.
2. Agent organisation: create AGENTS.md, .agents/ (roles, roles.toml, skills, hooks), the thin .claude/, .codex/ and .gemini/ adapters and scripts/run_role, as the plan describes. Confirm that Claude Code, Codex and Gemini CLI each load AGENTS.md and the skills.
3. Project: create the Cargo workspace, the crate skeletons, clippy.toml, rustfmt.toml, deny.toml, REUSE.toml, tools/code_style_check, scripts/check and CI.
4. Roadmap: split milestones 1 to 8 into tasks in docs/roadmap/tasks.json, each sized for one session, with dependencies and acceptance tests.
5. State: write docs/state/CURRENT.md and today's journal.

Code will be accepted if it adheres to:
* the DRY principle
* the KISS principle
* no comments in the source code
* full, unabbreviated names for variables, functions, structures, constants, etc.
* no paths in code: import every item with use and write HashMap, never std::collections::HashMap
* adherence to the Single Responsibility Principle
In this project, we also strongly prefer the following programming style:
Type::builder().field1(value).field2(value).build()
source.subscribe().operation1().operation2()

Big models (Claude Opus, GPT-6.1 Sol, Gemini 4 Carbon) plan and review. Mid and small models (Claude Sonnet and Haiku, GPT-6.1 Terra and GPT-6 Luna, Gemini 4 Neon and Hydrogen) write code, tests and docs. A reviewer never shares the implementer's vendor. Never modify app-refs/. Commit after every green step. When you need my decision, add it to docs/state/QUESTIONS.md and continue with other work. When milestone 0 is done, create docs/state/STOP and give me a summary of what you built and what you need from me.
```

Loop script, `scripts/agent_loop.sh`, without comments like the rest of the repo:

```bash
#!/usr/bin/env bash
set -uo pipefail
until [ -f docs/state/STOP ]; do
  scripts/run_role lead "Follow the resume-session skill, complete exactly one task, then follow the close-session skill." \
    >> docs/state/sessions.log || sleep 600
done
```

- `run_role` starts the lead's first available model from `roles.toml` with that tool's headless command and unattended flags: `claude -p` with `--max-turns` ([CLI reference](https://docs.anthropic.com/en/docs/claude-code/cli-reference)), `codex exec` ([Codex non-interactive mode](https://developers.openai.com/codex/noninteractive/)) or `gemini -p`. It logs each session's model and, where the tool reports it, the cost ([Claude Code headless docs](https://code.claude.com/docs/en/headless)), so `sessions.log` doubles as the cost ledger.
- To pause, create `docs/state/STOP`; the running session finishes its task first. The lead also creates it at the end of every milestone, so the loop waits for your check. To resume, delete it and start the script again.

## Risks, costs and how you steer

| Risk | What contains it |
| --- | --- |
| Quality drifts over hundreds of tasks | Rules as checks, a cross-vendor reviewer, a DRY sweep every 10 tasks, an architecture review per milestone |
| Tests pass while the feature is broken | Tests written before the code by another agent, virtual machine scenarios, the QA agent's screenshots against `app-refs/`, your checklist |
| Agents game the rules: dodge the denylist, split functions artificially, delete tests | Guards in `run_role` and the hooks, tests that only grow, a reviewer who judges intent |
| The three tools read different files | One `AGENTS.md`, skills in `.agents/skills/`, generated adapters and a canary check that each CLI loaded them |
| One vendor's limits or outage stalls the work | Fallback models per role in `roles.toml`; any big model can lead a session |
| A crash in the monolith closes every app | The firewalls from the architecture section; a panic hook saves a crash report and files a task; after two crashes within a minute the session restarts in a safe mode without the shell UI |
| GPU and driver bugs appear only on real hardware | Your laptop from M1 on, and a second machine with a different GPU vendor before 1.0 |
| Smithay and dependency updates break things | Pinned versions and one upgrade task per milestone with a full test run |
| Licence mistakes | GPL-3.0-only, so code from niri (GPL-3.0-or-later) and cosmic-comp (GPL-3.0-only, per its [Arch package](https://archlinux.org/packages/extra/x86_64/cosmic-comp/)) can both be reused with credit in `REUSE.toml`; `cargo-deny` allows only GPL-compatible licences |
| An autonomous agent with a shell | Its own machine, a token for two repositories only, a permission list per tool, none of your personal data |
| Costs run away across three bills | A budget per vendor and milestone, the cost ledger, the STOP file |
| New models keep arriving from three vendors | Anthropic's advice: every harness part encodes an assumption about what the model cannot do alone, so re-test the harness when a new model arrives ([Anthropic](https://anthropic.com/engineering/harness-design-long-running-apps)); the routing data shows which model earns which role |

**Costs.** In the same article, Anthropic's full harness built one browser app in about 4 to 6 hours for about $125 to $200. A desktop environment is many times larger and harder, so plan for a budget in the thousands of dollars rather than hundreds (my estimate). Measure the cost per task and per vendor during M1 from the ledger and set monthly caps from that. On subscriptions instead of the APIs, the limits become usage and calendar time rather than dollars, and three vendors give the project three pools of usage.

**Steering.**

- `docs/state/QUESTIONS.md` holds the agents' questions. Answer inline; the lead reads your answers at the next session start.
- `docs/state/STEER.md` is yours: write a direction there at any time and the lead turns it into tasks or decisions at the next session start.
- Every week the lead writes a digest: what shipped, what is blocked, cost, performance numbers and the latest demo video.
- The STOP file pauses everything, and each milestone gate pauses on its own.

## Sources

- [DriftWM](https://github.com/malbiruk/driftwm)
- [Launchpad bug 2026630: a GNOME Shell crash ends every app in the Wayland session](https://bugs.edge.launchpad.net/bugs/2026630)
- [iced renderer source](https://docs.iced.rs/src/iced_renderer/lib.rs.html)
- [Anthropic: Effective harnesses for long-running agents](https://www.anthropic.com/research/effective-harnesses-for-long-running-agents)
- [Anthropic: Harness design for long-running application development](https://anthropic.com/engineering/harness-design-long-running-apps)
- [Claude Code: hooks guide](https://code.claude.com/docs/en/hooks-guide), [CLI reference](https://docs.anthropic.com/en/docs/claude-code/cli-reference), [headless mode](https://code.claude.com/docs/en/headless), [request for .agents/skills support](https://github.com/anthropics/claude-code/issues/31005)
- [DevOps.com: Claude Code adds AGENTS.md fallback](https://devops.com/claude-code-adds-agents-md-fallback-cutting-instruction-file-sprawl/)
- [Codex: AGENTS.md and skills](https://developers.openai.com/codex/concepts/customization), [non-interactive mode](https://developers.openai.com/codex/noninteractive/)
- [Gemini CLI skills](https://geminicli.com/docs/cli/skills/), [AGENTS.md for Gemini CLI](https://www.mintlify.com/agentsmd/agents.md/compatibility/gemini-cli)
- [9to5Mac: OpenAI's model classes and GPT-6.1 Terra](https://9to5mac.com/2026/10/26/openai-upgrades-chatgpt-and-codex-with-new-gpt-6-1-terra-model/), [GPT-6 Luna](https://developers.openai.com/api/docs/models/gpt-6-luna.md), [The Batch: Gemini 4 Carbon, Hydrogen and Neon](https://www.deeplearning.ai/the-batch/carbon-hydrogen-neon-oh-my/)
- [Clippy lint list](https://rust-lang.github.io/rust-clippy/stable/index.html), [REUSE specification 3.2](https://reuse.software/spec-3.2/), [bon](https://docs.rs/crate/bon/latest), [jscpd](https://jscpd.dev)
- [libinput test suite](https://wayland.freedesktop.org/libinput/doc/1.27.1/test-suite.html)
- [cosmic-comp package, Arch Linux](https://archlinux.org/packages/extra/x86_64/cosmic-comp/)

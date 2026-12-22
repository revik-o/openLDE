# Decision records

| Record | Decision |
| --- | --- |
| [ADR-0001](ADR-0001-project-name.md) | The project is called openLDE |
| [ADR-0002](ADR-0002-licence-and-reuse.md) | GPL-3.0-only with REUSE.toml, design exports under a separate licence reference |
| [ADR-0003](ADR-0003-monolith-with-firewalls.md) | One process with three firewalls |
| [ADR-0004](ADR-0004-smithay-git-pin.md) | Pin Smithay to a git revision of master |
| [ADR-0005](ADR-0005-shell-ui-as-textures.md) | Shell UI is painted into textures inside the compositor; iced is the default bet |
| [ADR-0006](ADR-0006-toolchain-pin.md) | Rust 1.98.0 and edition 2024, pinned |
| [ADR-0007](ADR-0007-code-rule-enforcement.md) | The code rules are enforced by clippy and tools/code_style_check |
| [ADR-0008](ADR-0008-duplicate-detection.md) | jscpd and cargo-dupes detect duplicates |
| [ADR-0009](ADR-0009-google-vendor-through-antigravity.md) | The Google vendor runs through the Antigravity CLI |
| [ADR-0010](ADR-0010-model-roster.md) | Model roster with GPT-6.2 Sol for the big OpenAI tier |
| [ADR-0011](ADR-0011-harness-in-python.md) | The agent harness is written in Python 3, the product in Rust |
| [ADR-0012](ADR-0012-guard-outcomes.md) | Integrity failures are rescued and reset, process failures are reported |
| [ADR-0013](ADR-0013-test-layout.md) | Tests live where the guards can recognise them |
| [ADR-0014](ADR-0014-background-role-runs.md) | Roles run in the background and the lead waits in short steps |
| [ADR-0015](ADR-0015-milestone-branch.md) | Milestone 0 is reviewed on a branch before it reaches main |
| [ADR-0016](ADR-0016-crate-boundaries.md) | Crate dependency graph |
| [ADR-0017](ADR-0017-design-exports-licence.md) | Design exports are CC-BY-SA-4.0 |
| [ADR-0018](ADR-0018-agents-on-the-workstation.md) | The agent loop runs on the human's workstation |
| [ADR-0019](ADR-0019-ignored-acceptance-tests.md) | New acceptance tests start ignored and the lead enables them |
| [ADR-0020](ADR-0020-title-bars.md) | Title bars follow the UI kit and give way to client-drawn title bars |
| [ADR-0021](ADR-0021-bundled-inter-font.md) | The shell draws all text with the bundled Inter font (superseded by ADR-0031) |
| [ADR-0022](ADR-0022-dock-auto-hide.md) | The dock hides itself and slides in when the pointer reaches the bottom edge |
| [ADR-0023](ADR-0023-fast-supervisor-backoff-test.md) | The supervisor's backoff-reset test configures a short stable-run window |
| [ADR-0024](ADR-0024-isolate-toplevel-destruction.md) | Test toplevel destruction while its surface is still alive |
| [ADR-0025](ADR-0025-test-crash-report-with-default-hook.md) | Exercise Rust's default panic hook in the crash-report timing test |
| [ADR-0026](ADR-0026-test-sockets-in-the-runtime-directory.md) | Test sockets live in the runtime directory |
| [ADR-0027](ADR-0027-exit-polling-checks-once-more.md) | Tests that wait for a process to exit check once more after the deadline |
| [ADR-0028](ADR-0028-title-bar-macos-metrics.md) | Title bars use the macOS metrics: 28 px bar, 12 px buttons 20 px apart |
| [ADR-0029](ADR-0029-dark-default-colour-scheme.md) | Dark is the default colour scheme |
| [ADR-0030](ADR-0030-spotlight.md) | Spotlight: Alt+Space opens a centred search line at once, for applications and arithmetic |
| [ADR-0031](ADR-0031-noto-sans.md) | The shell draws text with bundled Noto Sans, the KDE Plasma default |
| [ADR-0032](ADR-0032-window-corner-radius.md) | Windows have 5 px rounded corners |
| [ADR-0033](ADR-0033-gesture-transitions.md) | Gesture transitions follow the fingers as a share of the touchpad, and every gesture has a keyboard twin |
| [ADR-0034](ADR-0034-everything-in-one-process.md) | Every openLDE component runs inside the openlde process; only Settings is a separate program |
| [ADR-0035](ADR-0035-window-shadows.md) | Windows cast soft shadows, larger for the focused window |
| [ADR-0036](ADR-0036-rubber-band-and-show-desktop.md) | Touchpad gestures stretch past their end like rubber; four fingers down shows the desktop |
| [ADR-0037](ADR-0037-corner-test-moves-and-nested-host-corner.md) | The maximized-corner test moves to T-1029; the nested resize test allows the host's rounded corner |
| [ADR-0038](ADR-0038-shadow-test-moves-and-render-tests-without-shadow.md) | The no-shadow test for maximized and fullscreen windows moves to T-1033; the older render tests open windows that cast no shadow |
| [ADR-0039](ADR-0039-test-deadlines-under-load.md) | Test deadlines follow shared constants; the hung-publisher test allows 150 ms of scheduling |
| [ADR-0040](ADR-0040-cursor-visible-state-test-is-a-unit-test.md) | T-1101's visible-state test is a unit test |
| [ADR-0041](ADR-0041-shake-to-find-the-pointer.md) | Shaking the pointer makes it grow so it can be found; Ctrl+Super tapped alone does the same |
| [ADR-0042](ADR-0042-failed-flush-is-not-testable.md) | T-1123 closes without a test, because flushing all clients cannot fail |
| [ADR-0043](ADR-0043-largest-mode-fastest-refresh-automatic-scale.md) | Each screen starts at its largest mode and fastest refresh, with an automatic scale |
| [ADR-0044](ADR-0044-remap-test-forgets-the-recorded-mode.md) | The decoration remap test forgets the mode recorded before the remap, so it proves a new configure |
| [ADR-0045](ADR-0045-titled-snapshot-shows-an-active-bar.md) | The titled title bar snapshot shows an active bar; a layout is inactive unless set active |
| [ADR-0046](ADR-0046-nested-motion-during-a-host-scale-change.md) | Pointer motion in flight during a nested host scale change may land once at the wrong place (T-1135 upstream) |
| [ADR-0047](ADR-0047-broken-pipe-limit-follows-the-log-bridge.md) | The host-loss test allows six Broken pipe lines once dependency errors reach the log (five from the bridge, one from winit) (superseded by ADR-0051) |
| [ADR-0048](ADR-0048-monitor-hotplug-may-wait-for-the-kernel.md) | Monitor hotplug may wait for the kernel's forced connector probe and blocking modeset; frames, input and dispatch never wait |
| [ADR-0049](ADR-0049-cursor-frame-callbacks-follow-the-pointer-output.md) | A cursor's frame callbacks come from the output under the pointer; its output membership follows the drawn pixels per surface |
| [ADR-0050](ADR-0050-wm-capabilities-list-what-works.md) | `wm_capabilities` lists each window action in the task that makes it work; the capability test expects exactly that set |
| [ADR-0051](ADR-0051-host-loss-allows-the-flush-error-line.md) | The host-loss test allows seven Broken pipe lines once calloop-wayland-source logs its flush error through the bridge; every such line must come from the log subscriber |
| [ADR-0052](ADR-0052-covering-shadow-test-probes-inside-the-output.md) | The covering-window shadow test probes beside the buffer, inside the output |
| [ADR-0053](ADR-0053-fullscreen-edge-test-checks-coverage.md) | The fullscreen edge test checks coverage, not the exact colour of resampled pixels |
| [ADR-0054](ADR-0054-one-unsafe-module-for-shm-capture.md) | One compositor module may use `unsafe` to copy a captured frame into a client shm buffer |
| [ADR-0055](ADR-0055-roles-run-on-claude-only.md) | Roles run on Claude models only while the human says so |

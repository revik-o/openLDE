approve

follow-up:
1. crates/compositor/src/drm_display.rs:120: any render or queue error ends `run_until` with `Unavailable` and the session exits. The nested backend does the same. A later task could retry or reset the screen before giving up.
2. crates/compositor/src/frame_feedback.rs:20: presentation feedback goes to the primary output only and without the `Vsync` flag. Frame callbacks for windows on a second lit output follow the primary output's frames. T-1042 and later should address this when layout work starts.
3. tests/scenarios/boot_to_background.toml:6: the steps `wait`, `signal` and the properties `frame_uniform_colour`, `frame_size`, `process_exit_code`, `console_active` and `active_session_seat` are outside the documented vocabulary (Q-T1041-1, answered A by the lead). The scenario runner task must adopt them. Acceptance test 2 cannot run until then, so the manual check on the laptop is the only evidence for the first frame, the page-flip loop and the SIGTERM return to the console.
4. crates/compositor/src/drm_backend.rs:17: `DrmDisplay::light` takes `((loop_handle, sender), background)` as a nested tuple to stay at three parameters. A small builder struct would read better.
5. Hotplug and udev change events are not handled (documented in compositor.md). A monitor connected after start stays dark until restart.

Checked in round 2: `scripts/check` is green. Since round 1 only docs changed (QUESTIONS.md, tasks.json, baton, review file). QUESTIONS.md differs from main only by the Q-T1041-1 block, and Q-0030 carries the human's answer.

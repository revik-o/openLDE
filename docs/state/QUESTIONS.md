# Questions for the human

Answer inline under each question; the lead reads the answers at the next session start.
Newest questions first. Each question names the options and the agent's recommendation.
Number a question asked on a task branch by its task, `Q-T1075-1`, `Q-T1075-2`: tasks run in
parallel and plain numbers collided three times on 2026-12-05. The lead and the human use
plain numbers on main.

## Q-0082 (2026-12-15) T-1030: how a minimized window comes back before the dock exists (lead)

T-1030 makes the title bar's minimize button hide a window and keep it in the window list. The
dock (M2) and Alt+Tab (M3) are the usual ways back, and neither exists yet, so in the M1
session a minimized window could not be brought back.

- A (recommended): a temporary shortcut, `Super+Shift+M`, restores the most recently minimized
  window (pressed again, the one before it), and an app asking for activation restores its own
  window. The shortcut goes away when the dock lands.
- B: the minimize button stays inactive until the dock exists; T-1030 waits for M2.

Answer: (human answer) B

## Q-0078 (2026-12-14) T-2057: where the daily wallpaper comes from, and whether it is on by default (lead)

You asked for a wallpaper that the DE fetches from the internet and changes every day. The
download runs on the services runtime, so the desktop never waits for the network; the picture
is cached, and an offline day keeps yesterday's picture. Tests use a local HTTP server, never
the real internet. Two choices are yours:

Source:
- A (recommended): Wikimedia Commons Picture of the Day. Free licences, a documented API with no
  key, and the photographer and licence come with each picture, so the DE can show credit.
- B: NASA Astronomy Picture of the Day. No key needed for low use, but some days are videos or
  copyrighted images, and the subjects are only space.
- C: Bing image of the day. Good landscapes, but the endpoint is undocumented and the images are
  licensed only as wallpaper for Bing users.
- D: Unsplash. Needs an API key registered to the project and rate limits apply.

Default:
- A (recommended): off until the user turns it on in the configuration (later the settings app),
  because it contacts a server every day and reveals the user's IP address to it.
- B: on by default.

Answer: (human, 2026-12-14) Source A, Wikimedia Commons Picture of the Day; default A, off
until the user turns it on.

## Q-0075 (2026-12-14) T-1131: the briefed click cannot both dismiss a menu and reach the other window (test author)

Acceptance test 1 says the user clicks on client B's window, "which dismisses A's popup", and B
then grabs with the serial of that press. While A's grab is open, the compositor gives such a
click to nobody (`popups.rs::click_outside_dismisses_grabbing_popup`, and the crate page), so B
gets no press serial. The follow-up it comes from (T-1085 round 3, item 1) is about the click
after a menu has closed, while Smithay's ended pointer grab is still installed.

`click_that_closes_a_menu_lets_the_window_it_reaches_open_one` therefore does this: the pointer
rests on B while A's menu is open, A destroys the menu without moving the pointer, and the next
click removes the ended grab and reaches B. The test fails if `dispatch_button` reads the
receiver before the dispatch.

- A (recommended): keep the test and reword the brief to "after A's popup closes".
- B: the click that dismisses A's popup should also reach B. That reverses T-1085's consumed
  click and needs its own task and decision record.

Answer: (lead, 2026-12-14) A. The brief was wrong: the click that dismisses a grabbing popup is
consumed (T-1085). Test 1 now reads "after A's popup closes", and the brief allows the shared
fixtures under `crates/compositor/tests/popup_support/` (review round 1 item 2).


## Q-0057 (2026-12-10) T-1123: `DisplayHandle::flush_clients` cannot return `Err` in `wayland-backend` 0.3.17

For the lead. No test or source file was written, following the brief's first note ("If there is
none, the test author asks the lead in `docs/state/QUESTIONS.md` with the options before writing
anything else").

`HeadlessState::flush_after_input` (`crates/compositor/src/input_action.rs:152-156`) calls
`self.display.flush_clients()` on `wayland_server::DisplayHandle`. Tracing the locked crates
shows that `flush_clients()` can never return `Err` for any client state:

- `wayland-server 0.31.14` (`src/display.rs:205-207`): `DisplayHandle::flush_clients` calls
  `self.handle.flush(None)`.
- `wayland-backend 0.3.17` (`src/rs/server_impl/handle.rs:63-75`, the pure-Rust server backend
  compiled here; `server_system` is not enabled): when `client` is `None`, `State::flush` loops
  over `self.clients.clients_mut()`, runs `let _ = client.flush();`, and unconditionally returns
  `Ok(())`. Every per-client socket error (`EPIPE` on a closed client, `EAGAIN`/`EWOULDBLOCK` on
  a full socket buffer) is discarded inside `wayland-backend`.
- Even with `server_system` enabled (`src/sys/server_impl/mod.rs:1298-1325`), `flush(None)`
  calls `wl_display_flush_clients` (C `void`) and unconditionally returns `Ok(())`.
- The `std::io::Result<()>` return type exists only because `Handle::flush(Option<ClientId>)`
  shares a signature with single-client `flush(Some(client_id))`.

Therefore no real client state can make `flush_clients` fail from outside. A headless test with
a closed or stalled client never reaches the `Err` branch of `flush_after_input` and passes even
if T-1101's change in `input_action.rs` is reverted.

Secondary note if choosing B or C: the brief puts the acceptance test in the integration test
`crates/compositor/tests/shortcuts.rs`, which can only reach `pub` items, while its second note
prefers keeping shortcut observation `pub(crate)`. `HeadlessState::apply_input` is already
`pub(crate)` and returns `Result<Option<SessionShortcut>, CompositorError>`, so a unit test under
`crates/compositor/src/` (like T-1101's `src/visible_state/tests.rs`, ADR-0040) needs no public
interface change, whereas `tests/shortcuts.rs` would need a new `pub` API on `RunningCompositor`
or `Compositor`.

Options:

- A (recommended): close/drop T-1123 without adding a fault-injection seam, matching T-1101's
  review ("if one can be built without a fault-injection seam") and the brief's first note. Keep
  `flush_after_input` as defensive code against future `wayland-backend` changes and note on
  `docs/architecture/crates/compositor.md` that `wayland-backend 0.3.17` discards per-client
  errors in `flush_clients`.
- B: reframe T-1123 as a unit test under `crates/compositor/src/` (or `tests/shortcuts.rs` with a
  new `pub` hook) that sends Ctrl+Alt+F2 while a real client has a closed or full socket and
  asserts `apply_input` returns `Ok(Some(SessionShortcut::SwitchToVirtualTerminal(2)))`. Pins the
  end-to-end invariant without fault injection, but passes even with T-1101's change reverted.
- C: relax the "no fault-injection switch" rule to allow a crate-private helper taking the flush
  result or flusher, unit-tested under `crates/compositor/src/`, so the `Err` branch itself is
  exercised and fails if reverted.

Recommendation: A.

Answer: (lead, nothing needed from the human) A, recorded in ADR-0042.

## Q-0058 (2026-12-10) T-1124: test hook `CapturedProcess::start_with_drain_delay` for acceptance test 2

For the lead. The tests are committed on the assumption A.

Acceptance test 2 (`tests/captured_output.rs::a_slow_drain_of_a_closed_pipe_is_not_reported_as_a_holder`)
runs as an integration test against the public interface of `CapturedProcess`. Once a child exits,
at most 64 KiB can remain in the kernel pipe buffer, which the drain thread copies in under a
millisecond on an idle machine, so an integration test cannot deterministically make the drain
thread outlast `STANDARD_ERROR_DEADLINE` (250 ms) without a hook. Added the test hook
`CapturedProcess::start_with_drain_delay(command, delay)` (mirroring `TestClient::registry_states`),
which sleeps `delay` in the drain thread before copying (`start` delegates to it with
`Duration::ZERO`), and updated `docs/architecture/crates/end_to_end_testing.md`.

- A (recommended, done): keep `CapturedProcess::start_with_drain_delay` as a test hook.
- B: move acceptance test 2 to a unit test inside `crates/end_to_end_testing/src/` through a
  decision record, removing the public method.

Recommendation: A.

Answer: (lead, nothing needed from the human) A: openlde_end_to_end_testing exists for tests, and TestClient::registry_states is the same kind of hook.

## Q-0050 (2026-12-10) T-1111: two tests still miss 50 of 50 when the machine swaps

For the lead. The 600 ms publisher wait is in. Under three batches of two clean build-and-test
loops, run twice, `hung_publisher_still_leaves_the_withdrawal_time_to_finish` passed 49, 49, 50
and then 49, 50, 50, so Q-0049's "50 of 50" is not met.
`nested_session_quits_cleanly_with_a_window_open` passed 49, 49, 49 and then 49, 49, 50: the
session did not announce its socket within the 20 s `ANNOUNCEMENT_TIMEOUT`, which the brief does
not list. This load was far heavier than the one the brief and round 1 describe (load average up
to 334 against 35 to 103, 10 to 15 GiB of swap in use in the second run). Numbers are in
`docs/research/exit-deadlines-under-load.md`.

- A (recommended): repeat the three batches when the machine is not swapping
  (`python3 target/measure/loaded.py` in the T-1111 worktree), and accept the task if they pass.
- B: also move `ANNOUNCEMENT_TIMEOUT` into `deadlines.rs`, measure the announcement time under
  load and widen it by the brief's rule.
- C: lower `PUBLISHER_WAIT_LIMIT` to 500 ms, the shortest the tests allow. Not tried.
- D: amend acceptance test 3 through a decision record to name the load it holds under.

Recommendation: A, then B if the announcement still times out.

Answer: (lead, nothing needed from the human) A. Repeated without swap (7 build jobs per loop, load 12 to 70): 150 of 150; numbers in the research note. B not needed.

## Q-0049 (2026-12-10) T-1111: the hung-publisher withdrawal can still run out of time under load

For the lead. `hung_publisher_still_leaves_the_withdrawal_time_to_finish` passed 50 of 50 runs
under two concurrent suites, but only 49 of 50 in two of three batches under the heavier load of
two clean build-and-test loops (`docs/research/exit-deadlines-under-load.md`). The test's bound of
1150 ms held. What failed is the product: `PublishedEnvironment` waits 800 ms for the publisher
and leaves the withdrawal 200 ms, and under that load the test's 100 ms withdrawal did not finish
in them. No test deadline changes this, and `crates/session/src` is not in the T-1111 brief.

- A (recommended): a follow-up task lowers `PUBLISHER_WAIT_LIMIT` from 800 to 600 ms, which gives
  the withdrawal at least 400 ms inside the same one second. The tests ask for a publisher wait of
  at least 500 ms. Not tried.
- B: the test author shortens the test's 100 ms withdrawal. T-1112 asks for 100 ms, so this needs
  a decision record.
- C: accept it. It failed only under a load heavier than two concurrent suites.

Recommendation: A.

Answer: (lead, nothing needed from the human) A, inside T-1111 round 2: the brief now lists `crates/session/src/published_environment.rs`; the publisher waits at most 600 ms, the withdrawal gets at least 400 ms.

## Q-T1021-1 (2026-12-06) T-1021: two `DecorationMode` types, one in the compositor and one in the test client

For the lead.

The brief names `DecorationMode` for both `ToplevelSnapshot::decoration_mode()` and
`TestWindow::configured_decoration_mode()`. `openlde_end_to_end_testing` may depend only on
`openlde_configuration` (`allowed_dependencies.toml`), and `openlde_compositor` may use it only in
tests, so one type cannot serve both. The test author gave the test client its own
`DecorationMode { ServerSide, ClientSide }` and `crates/compositor/tests/decorations.rs` imports
the two with aliases (`CompositorMode`, `ClientMode`).

Options:
- A (recommended, done) keep the two mirrored enums. No protected file changes, the cost is
  one four-line enum.
- B move one `DecorationMode` to `openlde_window_management` and allow
  `openlde_end_to_end_testing` to depend on it: needs the human's approval of a change to the
  protected `allowed_dependencies.toml`.

Answer: (lead, nothing needed from the human) A: two mirrored enums.

## Q-T1036-1 (2026-12-06) T-1036: two acceptance tests click a covered window

For the lead and the test author.

`copied_text_is_offered_to_focused_client` and `primary_selection_is_shared` cannot pass as
written, whatever the compositor does. `Applications::focus_target` clicks the Target window at
its top-left corner plus 4 pixels. The two 200 by 100 windows are cascaded 32 pixels apart, and
the earlier click on Source raised it (T-1019 raises on click), so that point lies inside
Source: the click reaches Source, the keyboard focus stays there, and Target is never offered
anything. A debug print in `focus_window_under_pointer` showed both clicks resolving to window 0.

Proof that the implementation is right: with a temporary local edit of
`clipboard_support/mod.rs` that clicks Target at its corner plus 90 pixels (outside Source), all
three tests pass with `--include-ignored`. The edit was reverted; tests are not touched.

Options:
- A (recommended) the test author changes `Applications::click` so the target click lands on a
  part of Target that Source does not cover (for example the bottom-right corner minus the
  inset), through a decision record, since acceptance tests only change that way. The
  implementer then removes the three `ignore` attributes.
- B the test author opens the windows with sizes or placement that do not overlap.
- C the compositor stops raising on click: rejected, T-1019 tests require it.

Answer: (lead, nothing needed from the human) A, without a decision record: these tests were written in this task and never merged, so the test author corrects them before they are enabled.

Done (test author, 2026-12-06): commit bcbb1b3; all three tests pass with `--include-ignored`.

## Q-T1014-3 (2026-12-06) T-1014: round 2 fixes have no acceptance test; resize scales the output

For the lead.

1. Review item 1 is fixed by drawing the whole startup-sized output scaled to fit the host
   window. `NESTED-1` keeps its mode, so output, mode, render target and placement agree.
   Options: A (recommended) keep this for T-1014; B a follow-up task where the output follows
   the host size, which announces a new mode and moves windows, and needs
   `output_registry.rs`, `window_registry.rs` and `compositor_state.rs`, none in the brief.
2. Neither fix has an automated test, and the existing helpers cannot express one:
   - Resize: the headless host never configures a new size. Options: A (recommended) accept
     review by probe; B give the host compositor a way to resize a toplevel, then assert that
     a client placed in the nested output still shows in `host.render_frame()` at 400 by 240
     (the nested client also needs no frame callback for this); C a unit test of
     `HostWindow::fitted_scale`, which first has to become a free function.
   - Drop: `start_nested` needs the main thread, which libtest does not give a test. Options:
     A (recommended) a `harness = false` test target in `crates/compositor` or
     `crates/session` that starts a headless host, calls `start_nested`, drops the handle and
     asserts that connecting to the socket fails and the socket file is gone; B accept review
     by probe.
3. The drop fix was probed with a temporary patch to `main.rs`, since reverted: connecting
   worked before the drop and failed after it, and the socket file was removed. The resize fix
   was not run against a resizing host.
4. A handle dropped on a thread other than the starting one still keeps the resources until
   that thread ends: they are `!Send` and parked in its thread-local. The crate page says so.

Answer: (lead, nothing needed from the human) 1: A, scaling stays; T-1083 makes the output follow the host size. 2: resize B is T-1083's; drop A, acceptance test 3 (`nested_drop.rs`, `harness = false`).

## Q-T1014-2 (2026-12-05) T-1014: one public method beyond the brief, and what nested mode lacks

For the lead.

- `RunningCompositor::run_until(shutdown)` is not in the brief's public interface. winit only
  runs on the main thread, so the nested loop cannot run on a spawned thread, and the caller
  needs a way to run it that ends on SIGTERM. Options: A (recommended) accept the method;
  B another shape, which still needs some public way to run or wait.
- The brief's goal says the window "takes keyboard and pointer input". Host input events arrive
  and are dropped: there is no seat before T-1016 and T-1017, and their dependencies do not
  include T-1014. Recommendation: whichever of them lands after this task forwards the nested
  events.
- Clients get no frame callbacks (T-1039), so in nested mode a client that waits for them shows
  only its first frame.
- The manual check with `foot` was not run: `foot` is not installed here, and this session did
  not open a window on a real desktop. `foot` may also need globals the compositor lacks.
- Files outside the brief's list, inside the `tasks.json` list: `compositor/src/lib.rs`
  (`mod nested_backend;`) and `offscreen_output.rs` (`background` is now `pub(crate)`).
- New locked crate: `nix` 0.31.3 (MIT), through calloop's `signals` feature in `session`.

Answer: (lead, nothing needed from the human) A: `run_until` accepted. Forwarding nested input goes to T-1016 and T-1017 (they now depend on T-1014); frame callbacks stay with T-1039.

## Q-T1014-1 (2026-12-05) T-1014: what the acceptance test needs, and what it does not cover

For the lead; no human input is needed unless CI turns red.

To enable: delete the `#[ignore = "T-1014: failing until implemented"]` line in
`crates/session/tests/nested_startup.rs`. `scripts/smoke_test` already runs that test file and
needs no change. The test brings its own host (the headless compositor) and sets
`LIBGL_ALWAYS_SOFTWARE=1`, so it needs no running desktop session.

Findings from a throwaway probe (Smithay `winit::init::<GlesRenderer>` against the headless
host, not committed), for the implementer:

- `winit::init` panics off the main thread ("Initializing the event loop outside of the main
  thread"). `start_nested()` cannot call it on a spawned thread the way `start_headless` works.
- On the main thread it initialised a 1280 x 800 window and submitted one frame. A second
  `submit` did not return within 15 s, because the headless host sends no frame callbacks. The
  implementation must never submit while the host still owes a frame callback, or must not wait
  for one at all. A hidden window on a real host is expected to behave the same way.

Not verified: that the CI runner has the Mesa EGL runtime. `.github/workflows/ci.yml` installs
`libegl-dev` without recommended packages and is protected. If the enabled test fails there in
EGL initialisation, the human has to add `libegl-mesa0` and `libgl1-mesa-dri` to it.

Gap: the brief's test does not check that a window appears on the host, so an `openlde --nested`
that only started a headless compositor would pass it.

- A (recommended): also assert that `host.toplevel_snapshots()` has a mapped toplevel after the
  socket is printed. The probe's window was listed by the host (mapping state not checked).
- B: leave it to the manual check with `scripts/run_nested`.

Answer: (lead, nothing needed from the human) A: the test also asserts a mapped toplevel on the host (acceptance test 2). If CI lacks Mesa, the lead asks the human then.

## Q-T1013-3 (2026-12-05) T-1013: follow-up 1 needs a file outside the brief

For the lead. Follow-up 1 of review round 2 is not fixed. After `WindowList::place_waiting`, the
only public way to read a placed geometry is `WindowList::geometry(identifier)`, a linear search,
and `WindowRecord::geometry` is private to `window_management`. The brief allows only
`crates/compositor/src/` and the compositor crate page.

- A (recommended): a follow-up task (or an extended file list) for `crates/window_management/src/`
  and its crate page, where `place_waiting` returns the `(WindowIdentifier, Rectangle)` pairs it
  placed and `WindowRegistry` stores those origins, replacing `remember_origins`.
- B: accept the cost; it is paid once, when the first output connects with windows waiting.

Answer: (lead, nothing needed from the human) No follow-up task: the remaining linear search runs only for windows waiting for the first output, and 1,000 of them placed in 16 ms.

## Q-T1013-2 (2026-12-05) T-1013: acceptance tests for review round 2, item 1

For the lead and test author. No existing test covers the new behaviour; the implementer did not
run these cases. Proposed tests in `crates/compositor/tests/render_windows.rs`, each with a
640 x 480 `HeadlessOutput` and a 200 x 100 window:

1. `explicit_headless_output_captures_a_mapped_window`: no `outputs`; every window pixel appears
   in the frame.
2. `mismatched_advertised_output_is_rejected`: `outputs` whose first record differs in size or
   scale makes `start_headless` return `CompositorError::Unavailable`; with empty `outputs`,
   `connect_output` of such a record returns the same error.
3. `scaled_headless_output_draws_the_window_scaled`: scale 2.0, no `outputs`; the window colour
   fills its geometry multiplied by 2, background elsewhere.

- A (recommended): add all three.
- B: add only the first, which is the reviewer's case.

Answer: (lead, nothing needed from the human) Tests 1 and 2: the reviewer's case and the rejection. Scaling is beyond this task.

## Q-T1013-1 (2026-12-05) T-1013: the brief's file list omits `lib.rs`

For the lead and reviewer. The implementation is committed on the assumption A.

The brief asks for a new `crates/compositor/src/render_list.rs` but does not list
`crates/compositor/src/lib.rs`, where the module has to be declared. The implementer added the
single line `mod render_list;` there. No public item changed.

- A (recommended): accept the line and add `lib.rs` to the brief's file list.
- B: declare the module from a listed file with a `#[path]` attribute.


Answer: (lead, nothing needed from the human) Listed: the brief now allows all of `crates/compositor/src/`.
## Q-T1082-1 (2026-12-05) T-1082: one of the three acceptance tests passes before the fix

For the lead. The tests are committed on the assumption A.

`output_update_during_a_query_leaves_no_queue_alive` passes on the current code: an output query
destroys every object it creates before its queue is dropped, so the client discards later
updates. The test is not vacuous: with the `release` call in `OutputEvents::collect` removed it
fails with `left: 1, right: 0`. The other two tests fail as expected. It carries the same ignore
marker as they do, as the role's instructions ask.

- A: keep it as a regression guard; the lead removes its marker with the others.
- B: the lead knows another path that leaks in an output query and changes the brief to name it.

Recommendation: A.

Answer: (lead, nothing needed from the human) A. It is a regression guard that is shown to fail without the release call.

## Q-0027 (2026-12-05) T-1075: the session roundtrip does not join the client's serialisation

For the lead and reviewer. The implementation is committed on the assumption A.

The brief says the session's roundtrip must take part in the client's serialisation of roundtrips.
A shared lock would let a blocked session roundtrip hold up `open_window`, queue drops and client
queries, and `open_window` would still read the connection without it. Instead every roundtrip,
including the session's, now uses one wait that reads without blocking and rechecks its condition
every 5 ms, so a sync reply read by another thread cannot strand it. No roundtrip needs
serialising. The cost is a wake-up every 5 ms while a thread waits.

- A: accept; the lead rewords the note of acceptance test 2.
- B: also make `SurfaceSession::roundtrip` take a lock shared with the client's queries; a query
  then waits for as long as a session roundtrip is blocked.

Recommendation: A.

Answer: (lead, nothing needed from the human) A. A bounded wait that rechecks its condition is better than the lock the brief suggested: no roundtrip can hold up another. The lead rewords acceptance test 2's note.

## Q-0026 (2026-12-05) T-1075: two of the three acceptance tests pass before the fix

For the lead. The tests are committed on the assumption A.

`session_roundtrip_and_output_query_on_two_threads_both_finish` and
`session_dropped_during_a_query_on_another_thread_lets_the_query_finish` pass against the
current client. The hang needs one thread to read the other's sync reply in the few instructions
between its flush and `prepare_read`, and neither the test nor the peer can force that
(T-1076 review round 1 needed a debugger). Stress variants did not hang either: 1500 rounds,
16 client pairs with 1000 rounds each and a compositor without its 1 ms pause, and 64 pairs.
They were dropped; the committed tests use one client and 300 rounds.

- A: keep both unmarked as regression guards that rarely detect the race; the reviewer checks by
  reading that `SurfaceSession::roundtrip` and the queue drop are coordinated with the client's
  other roundtrips.
- B: add a test hook that pauses a roundtrip between flush and read, so both fail on demand; this
  changes the public interface, which the brief rules out.

Recommendation: A.

Answer: (lead, nothing needed from the human) A. Keep both as regression guards; the reviewer checks the coordination by reading the code.

## Q-0023 (2026-12-05) T-1079: one test already passes, and how the other observes a queue (raised as Q-0022 in parallel with T-1081's)

For the lead. The tests are committed on the assumption A for both points.

1. `open_window_maps_against_the_test_compositor` passes against the current client now that the
   fake compositor offers `xdg_wm_base` and answers `wl_shm`. It is missing coverage, not a bug,
   so ADR-0019's "shows that it fails" cannot be met without inventing a requirement. Temporary
   mutations of the client (wrong colour, halved width) each made it fail on the matching
   assertion.
   - A: accept it as a coverage test.
   - B: name the behaviour `open_window` lacks, and the test author adds an assertion for it.
2. A leaked object queue cannot be seen through the public interface. The brief allows no
   interface change, so `dropped_session_with_pending_events_releases_its_queue` requires
   `TestClient::registry_states` to also return, for each surface session, at least one weak
   reference to state that a pending event of that session's queue keeps alive (for example the
   object data of its `wl_shm`). The test cannot tell what a reference points to, so the
   reviewer must check that.
   - A: widen what the existing test hook reports.
   - B: add a separate hook for queues; the brief then allows the interface change and the test
     changes with it.

Notes for the implementer and reviewer:

- The test drops one session whose events are already queued and one whose events arrive only
  after the drop, so draining the queue without first reading those events is not enough.
- With a throwaway hook and no fix, the final assertion reported 2 live queues, and the existing
  `registries_from_global_interfaces_and_sessions_are_released_after_hotplug` failed too. With
  the same hook and no `wl_shm.format` events the new test passed.
- No acceptance test covers the window queue half of the goal.
- `tests/fake_compositor/mod.rs` has `#![expect(dead_code, reason = "...")]`, because each test
  binary uses only part of it; it needs the reviewer's approval.

Recommendation: A for both.

Answer: (Human answer) A for both.

## Q-0024 (2026-12-05) T-1080: `std` alone cannot capture a backtrace while the writer resolves one (raised as Q-0023 in parallel with T-1079's)

For the lead. The failing test is committed and passes under either A or B.

The brief's note suggests capturing unresolved frames and resolving them on the writer thread.
The hook already does that: `Backtrace::force_capture` resolves lazily, on the writer. The wait
comes from `std` itself, which takes one lock for both capture and resolution (see the crate
page). The brief lists neither `Cargo.toml` file, and says the public interface does not change.

- A: add the `backtrace` crate to `openlde_session`. The hook captures raw frames and the writer
  resolves them one frame at a time, releasing that crate's lock between frames. The brief's
  files grow by `Cargo.toml`, `crates/session/Cargo.toml` and `Cargo.lock`. Not tried: the first
  frame's resolution reads the debug information under the lock and may exceed 50 ms, and the
  writer must not take the lock back before a waiting hook gets it.
- B: `std` only. While the writer is resolving, the hook skips the backtrace and the report says
  so. Stays within the brief's files, but that report has no backtrace, and a previous hook that
  prints one (`RUST_BACKTRACE` set) still waits for the writer.

Recommendation: A, because every report keeps its backtrace; B if A cannot meet 50 ms.

Implementer note (2026-12-05, claude-sonnet-5-5): B is implemented in `e57bf39` because this
question had no answer and A needs files the brief does not list. A was not tried. Choosing A
later means adding the three files to the brief and replacing that commit's gate. The T-1079
branch also has a Q-0023 (commit `07aaff3`), so one of the two needs a new number at merge.

Answer: (lead, nothing needed from the human) B, as implemented in e57bf39. The goal is that the compositor never waits; a report without a backtrace needs two overlapping panics, and `RUST_BACKTRACE` is unset in a normal session. A adds a dependency without a sure 50 ms.

## Q-0022 (2026-12-05) T-1081: the test's backoffs had to shrink with the stable-run window

For the lead. The test is committed on the assumption A.

The brief wants `long_panicking_poll_counts_toward_the_backoff_reset` to take under one second
with its assertions kept. A 200 ms window alone cannot do that: the test also waits two backoffs
of `initial_backoff`, which was 1 s, so it would still take over 2 s. The test author therefore
changed `initial_backoff` from 1 s to 250 ms, `maximum_backoff` from 2 s to 500 ms and the upper
bound of the retry delay from 1750 ms to `initial_backoff * 7 / 4` (437.5 ms, the same ratio).
The receive timeouts are now 5 s each. The assertion still tells the initial backoff from the
doubled one, but the room for scheduling delay falls from 750 ms to 187.5 ms. ADR-0023 names
only the window and the blocking time.

- A: accept; the lead adds the backoffs to ADR-0023 or the brief.
- B: keep the 1 s and 2 s backoffs and the 1750 ms bound, and relax "under one second" to about
  2.5 s; the test author restores those values.

Recommendation: A. If the test turns out to be intermittent on a loaded machine, choose B.

Answer: (lead, nothing needed from the human) B. `scripts/check` runs tests in parallel on a busy machine; 187.5 ms of room invites an intermittent failure. Keep the 1 s and 2 s backoffs and the 1750 ms bound; about 2.5 s still saves almost a minute. ADR-0023 and the brief now say so.

## Q-0021 (2026-12-05) T-1076: the fix changes more source files than the brief lists

For the lead. The implementation is committed on the assumption A.

The brief lists `registry_watch.rs` and `test_client.rs`. "No registry keeps a reference cycle"
also covers the registries of surface sessions and of `open_window`, so the client now has one
registry that belongs to no event queue. That also changed `surface_session.rs`,
`output_events.rs`, `window_queue.rs`, `window_dispatch.rs` and `client_events.rs`, all inside
`tasks.json`'s `crates/end_to_end_testing/src/`.

No automated test calls `open_window`, so its new global binding compiles but has not run.
Separately, a session or window queue dropped with undispatched events of its own objects (for
example `wl_shm.format`) can still keep that queue alive; this involves no registry.

- A: accept; the lead updates the brief and adds follow-up tasks for an `open_window` test and
  for the object event queues.
- B: keep to the brief's files; the surface session and window registries then keep their cycles
  and the second acceptance test cannot pass.

Recommendation: A.

Answer: (lead, nothing needed from the human) A. The goal covers every registry of the client, so all of `crates/end_to_end_testing/src/` is in scope, as tasks.json says; the brief now lists it. T-1079 adds an `open_window` test and releases object queues dropped with pending events.

## Q-0020 (2026-12-05) T-1076: test hook and test compositor go beyond the brief

For the lead. The tests are written and committed on the assumption A.

1. The brief says "Public interface: No change", but the tests it names are in `tests/`, which
   can only reach `pub` items. The test author added the stub
   `TestClient::registry_states(&self) -> Vec<Weak<dyn Any + Send + Sync>>` and listed it on
   the crate page.
2. `end_to_end_testing` may not depend on `openlde_compositor`, not even in tests
   (`tools/code_style_check/allowed_dependencies.toml`), so "connect a second output on the
   compositor" runs against a small `wayland-server` compositor in
   `tests/fake_compositor/`. This adds `wayland-server` to the root `Cargo.toml` and two
   dev-dependencies to the crate's `Cargo.toml`.
3. The brief's file list lacks `src/surface_session.rs`; the second test also needs the
   session's registry observed and released (`tasks.json` allows all of `src/`).

- A: accept all three; the lead updates the brief.
- B: allow `openlde_compositor` as a test dependency (human approval, protected file); the test
  author then replaces the test compositor.

Recommendation: A.

Answer: (lead, nothing needed from the human) A. `TestClient::registry_states` is part of the public interface, the test compositor under `tests/fake_compositor/` stays, and `wayland-server` may be added for it; the brief now says so.

## Q-0018 (2026-12-05) T-1074: the title is painted 1.5 px above the centre of the bar

The test author rendered "Files" at 480 px, light, from `69d5968` and did not approve it. Font size,
colour (darkest pixel is exactly `title_text`) and horizontal centring are right. The ink covers
rows 13 to 23 of the 40 px bar: 13 px free above, 16 px below, so its centre is at 18.5 and not
20. It visibly sits higher than the button glyphs. The brief says "vertically centred in the bar".

Likely causes, inferred from the font metrics and not confirmed in the cosmic-text or swash source:
the line box is centred, which puts the baseline at 24.73, but the glyphs land on 24; hinting makes
the 9.46 px capitals 11 px tall, all of the extra upwards.

- A: the implementer places the baseline so that the capitals are centred within 1 px (rows 15 to
  24 or 14 to 25, depending on hinting), then the test author renders the PNG again.
- B: accept line box centring as it is; the test author commits the current rendering.

Recommendation: A. An approved PNG would lock the offset in. The current rendering is in
`target/tmp/title_bar_snapshot/title_bar_titled_light.actual.png` of the T-1074 worktree.

Answer: (lead, nothing needed from the human) A. The brief asks for the title vertically centred; centre the capitals (cap height) within 1 px, then the test author renders the PNG.

## Q-0017 (2026-12-05) Who commits the approved title bar PNGs of T-1025?

The T-1025 brief says the implementer renders `crates/shell_interface/tests/snapshots/title_bar_light.png`
and `title_bar_dark.png` and commits them with the implementation. `.agents/hooks/run_hook` and
`scripts/guard_role_result` forbid implementers to write anything under `**/tests/**`, so the
implementer cannot do that.

- A: after the implementer makes `title_bar_pixels_follow_the_tokens` pass, the lead runs the test
  author again, which renders the two PNGs and commits them before the review.
- B: the lead renders and commits them itself.
- C: change the guards so implementers may add new files under `tests/snapshots/` (needs your edit
  of protected files).

Recommendation: A. It keeps the guards as they are and the reviewer still opens both images. To
render: put any PNG at each approved path, run
`scripts/test title_bar_matches -- --include-ignored`, then copy
`target/tmp/title_bar_snapshot/<name>.actual.png` over it.

Answer: (lead, nothing needed from the human) The test author's recommendation: the implementer makes the pixel test pass, then the test author renders and commits the two approved PNGs, then the review. The brief says so.

## Q-0016 (2026-12-05): Which font does the shell use for text?

The design exports in `app-refs/` turn every text into paths, so they name no font. Title bars
(T-1074), the dock labels, the start menu and every popup need one, and snapshot tests need the
same font on every machine, including CI.

- A: bundle Inter (SIL OFL 1.1) in the repository for the shell and its tests; at run time the
  shell uses the bundled copy. A `.license` file next to the font covers REUSE, and deny.toml is
  untouched because it is not a crate.
- B: use the system's default sans-serif through fontconfig at run time, and bundle a font only
  for tests. Snapshots then differ from what users see.
- C: another font you name, bundled as in A.

Recommendation: A, or C if you know the font the design was drawn with. Until then T-1025 paints
the title bar without text and T-1074 waits.

Answer: (Human answer) A.

## Q-0015 (2026-12-05) Fix the intermittent `panic_is_logged_with_widget_name` failure?

`crates/shell_interface/tests/panic_boundary.rs::panic_is_logged_with_widget_name` failed once
in a `scripts/check` run in the T-1023 worktree with empty captured logs, and once in 100 runs of
`cargo test -p openlde_shell_interface --test panic_boundary`. T-1023 does not touch that crate.
A likely cause, not verified: the other tests in the binary reach the same `error!` call without
a subscriber in parallel, and tracing caches that call site as disabled. T-1071 (in review) uses
the same test as an acceptance test.

- A. The lead gives a test author a task, or adds it to T-1071, to make the log capture
  independent of test order, with a decision record because it is an acceptance test.
- B. Leave it and rerun `scripts/check` when it fails.

Recommendation is A: an intermittent red check blocks unrelated tasks.

Answer: (lead, nothing needed from the human) T-1071 fixed the flaky test; it runs the assertion in a child process and checks that exactly one test passed. Merged in 5c85904.

## Q-0014 (2026-12-04) Who should review the M1 branches while the other vendors are unavailable?

The plan requires an independent reviewer before a task can land. T-1005
is the first review that gates the headless compositor work. Its initial
review found four issues, and the worktree at `target/worktrees/T-1005`
contains the fixes and passing acceptance tests. T-1007 is also ready in
`target/task-checkouts/T-1007` with its acceptance test enabled.

- A. Use a human as the independent reviewer. Record approval or findings
  for a specific task and commit after reviewing its brief, diff and tests.
- B. Keep the candidates queued until a different vendor is available.

Recommendation is A if a reviewer is available. Start with T-1005 at
`7405c98` so its dependent compositor tasks can be picked up after approval
and merge. The existing review and merge gates still apply.

Answer: (Human answer) B.

## Q-0013 (2026-12-04) May T-1058 regenerate the Claude adapter entries?

`scripts/check` checks that every executable in `scripts/` appears in the
generated `.claude/settings.json` allow list. T-1058 adds the planned
`scripts/build_vm_image` command, so adapter parity fails until the settings
include two generated entries for that command. The adapter is protected.

- A. Authorize the two generated entries for `scripts/build_vm_image` and
  `./scripts/build_vm_image` in the T-1058 change.
- B. Keep T-1058 pending until you update the adapter yourself.

Recommendation is A. This is a repository configuration change and requires
no Claude Code session.

Answer: (Human answer) A.

## Q-0012 (2026-12-04): May T-1004 update Cargo.lock?

T-1004 permits adding `rustix` and `wayland-client` dependencies but does not list
`Cargo.lock` among the allowed files. Cargo must add both to the crate's dependency list in
the lockfile; `scripts/test` and `scripts/check` use `--locked`.

- A: allow the generated `Cargo.lock` update for this task.
- B: revise the task's dependency or file-scope requirements.

Recommendation: A. The full check and both acceptance tests passed with the generated update.
The implementer restored `Cargo.lock` to respect the current brief; the lead can apply the
update after resolving the scope.

Answer: (lead, nothing needed from the human) A. `Cargo.lock` is generated: a task that may add a dependency may update it. The briefs and the implementer role now say so.

## Q-0011 (2026-12-04): scripts/check is red in every task worktree

`scripts/lead_task start --worktree` puts worktrees under `target/worktrees/`. In
`scripts/check_duplicates`, `cargo dupes --exclude target` then excludes every source file and
stops with `Error: No source files found`. The same command without `--exclude target` passes
in the T-1004 worktree, so the path is the likely cause. `scripts/check` stops at this stage,
so licences, dependencies and smoke do not run after it.

- A: the lead changes `scripts/check_duplicates` so that only the repository's own `target/`
  is left out, for example by analysing `crates` and `tools` only (not tried yet).
- B: `scripts/lead_task` puts worktrees outside `target/` (a protected file, needs your
  approval).

Recommendation: A, before the implementer of T-1004 runs, because `scripts/lead_task enable`
also requires a green `scripts/check`.

Update (test_author, same day): the stop hook required a fix, so option A is done in another
form, in commit 48d9767: the exclude is now `"$PWD/target/"`. `scripts/check` is green in the
T-1004 worktree. Nothing blocks on this question; please review the change to the gate.

Answer: (lead, nothing needed from the human) Option A on main in 58d838a: `cargo dupes` runs without `--exclude target`, because it already skips `target/`; the T-1004 change is replaced by it.

## Q-0010 (2026-12-04): How should server-side title bars look?

No canvas shows an openLDE title bar: the Telegram canvas shows Telegram's own controls drawn
over its content. M1 needs title bars for applications that ask for server-side decorations
(terminals such as foot, many Qt and SDL apps).

- A: a 40 px bar in `surface/titlebar` (#EEF1F5 light, #1D2129 dark), the title in
  `text/primary`, and the UI kit's "Window controls" (three 24 px circles, 28 px apart) on the
  right, with the window's 12 px corner radius on top.
- B: the Telegram look: no separate bar, white line glyphs over the window's own top edge
  (only possible for clients that draw their own header).
- C: you add a canvas of a decorated window to `app-refs/`.

Recommendation: A for M1 (T-1022, T-1024, T-1025); C whenever you have time, and the tokens
follow it.

Answer: (Human answer) A. Also would like to mention that titlebar can be hided when Application like `telegram` have custom title bar. I guess you know this

## Q-0009 (2026-12-04): Push the milestone branch and merge it into main?

M0 is on the local branch `milestone/m0-foundation`, one commit per green step on top of
`Initial commit`; nothing is pushed. `origin` is `git@github.com:revik-o/openLDE.git`.

- A: push the branch, open a pull request and merge it after your review (CI runs on it).
- B: merge locally into `main` after your review, then push `main`.
- C: keep everything local for now.

Recommendation: A, so the CI workflow in `.github/workflows/ci.yml` runs once before the loop
starts. From M1 on, the lead squashes each task into one commit on `main` (ADR-0015).

Answer: (Human answer) Simply, after review just push into main

## Q-0008 (2026-12-04): Export the Figma variables and icons into app-refs/?

`app-refs/` holds 22 PNG canvases only. The colours in `docs/research/design-references.md`
were sampled from pixels, so they are close but not exact, and alpha, blur and shadows are
unknown.

- A: add the colour, spacing, radius and text-style variables as JSON, and the custom icons
  (start button, tray, popup glyphs) as SVG.
- B: keep PNGs only; the theme tasks measure from pixels.

Recommendation: A, before M2 starts (task T-2001 reads them). Agents never write to `app-refs/`.

Answer: (Human answer) A. I've prepare all staff. Look into `app-refs/json/` and `app-refs/svg/`

## Q-0007 (2026-12-04): Budget and usage caps per vendor

The plan asks for a budget per vendor and milestone. Today `roles.toml` caps each Claude
session through `max_budget_usd` (lead 40, implementer_big 30, implementer 15, reviewer 10,
doc_writer 3 USD); every session also ends after 180 minutes, Codex and Antigravity sessions
are otherwise bounded only by their own usage limits, and
`run_role` moves to the next vendor when one reports a limit. `docs/state/sessions.log`
records model, duration and, where reported, cost and tokens.

- A: subscriptions only: no dollar cap, the lead reports usage weekly in the journal.
- B: a monthly dollar cap per vendor that you name; the lead creates `docs/state/STOP` when the
  ledger reaches it.
- C: other limits you name.

Recommendation: A for the first 20 M1 tasks, then B with caps set from the measured cost per
task.

Answer: (Human answer) A.

## Q-0006 (2026-12-04): Confirm the model roster and Antigravity as the Google tool

Two deviations from the plan, both verified on this machine (`docs/research/models.md`,
`docs/research/agent-tools.md`):

1. The big OpenAI model is `gpt-6.2-sol`: Codex lists `gpt-6.1-sol` as "previous generation"
   (ADR-0010).
2. Google models run through the Antigravity CLI (`agy`), which reads `AGENTS.md`,
   `.agents/skills/` and `.agents/hooks.json` natively; Gemini CLI is not installed (ADR-0009).

- A: confirm both.
- B: keep `gpt-6.1-sol` and/or install Gemini CLI instead (the `.gemini/` adapter is ready).

Recommendation: A.

Answer: (Human answer) A. And Gemini CLI has installed as `agy`

## Q-0005 (2026-12-04): Where should the unattended agent loop run?

The plan recommends a machine or virtual machine just for the agents, without personal files or
SSH keys, and a GitHub token limited to the two repositories. Milestone 0 ran on your own
workstation under your account. The hooks block edits and deletes outside the repository, but
agents can still read your home directory and use your SSH key for `git push`.

- A: a dedicated virtual machine (KVM works here) with its own GitHub token.
- B: a separate Linux user account on this machine with its own token.
- C: keep running here as you.

Recommendation: A or B before `scripts/agent_loop.sh` runs unattended; C is fine for
interactive sessions you watch.

Answer: (Human answer) Let's use C option. I would like to see the Linux DE and how it works

## Q-0004 (2026-12-04): Licence for the design exports in app-refs/

`REUSE.toml` marks `app-refs/**` as `LicenseRef-openLDE-design-references` with a placeholder
text in `LICENSES/`. The canvases show third-party logos (Telegram, browsers, and others),
which stay their owners' trademarks whatever licence you choose.

- A: CC-BY-SA-4.0 for your own design work, with a note that third-party logos are excluded.
- B: GPL-3.0-only like the code.
- C: all rights reserved, used only to develop openLDE (keep the LicenseRef and write its text).

Recommendation: A; it fits design assets better than GPL and lets others reuse the look with
credit.

Answer: (Human answer) A. CC-BY-SA-4.0

## Q-0003 (2026-12-04): Install system packages for M1 and later

Missing on this machine (`docs/research/machine-setup.md`), and agents may not use `sudo`:

```sh
sudo apt install libinput-dev libgbm-dev libdrm-dev libpam0g-dev mmdebstrap
```

- `libinput-dev`, `libgbm-dev`, `libdrm-dev`: Smithay's DRM/KMS and libinput backends
  (T-1041, T-1042). Earlier M1 tasks (headless and nested) build without them.
- `libpam0g-dev`: the lock screen's authentication (M6).
- `mmdebstrap`: one candidate for building the virtual machine image without root; T-1057
  researches the options and may ask for a different tool.

Recommendation: install them now, so the loop is not blocked at T-1041.

Answer: (Human answer) Done

## Q-0002 (2026-12-04): Settings repository name

M7 builds the settings app in its own repository. The plan calls it `linux-de-settings`; the
project is now openLDE (ADR-0001).

- A: `openLDE-settings`.
- B: another name.

Recommendation: A. Nothing is needed before M5 ends.

Answer: (Human answer) openLDE-settings

## Q-0001 (2026-12-04): Approve milestone 0

Milestone 0 is done: research notes, decision records, the agent organisation, the workspace
with its checks and CI, and 297 tasks for M1 to M8. Please go through
`docs/testing/manual/M0-checklist.md` (about one hour), then answer here.

- A: approved; the lead marks T-0001 done, removes `docs/state/STOP` and the loop may start.
- B: changes needed: list them; the lead turns them into tasks or decision records first.

Recommendation: review the checklist, especially the task list (`docs/roadmap/tasks.json`)
and the rules in `clippy.toml` and `tools/code_style_check/`, which agents cannot change later
without you.

Answer: (Human answer) Approved

## Q-0019 (2026-12-05) Three process changes: limit reset times, the watchdog, a reviewer bar

Asked in chat by the lead; the human answered there and the lead records it here.

1. May `scripts/run_role` (protected) pause a vendor until the reset time its limit message
   reports, instead of a flat hour? Codex said "try again at 1:36 PM" and stayed paused an hour
   longer than needed.
2. The lead watchdog's Codex lead cannot start nested roles: restart it, or redesign it?
3. Should reviewers get an explicit bar: findings must be reached through realistic use, and
   contrived inputs become follow-up tasks?

Answer: (Human answer, in chat) "1. yes, change run_role to use Codex's reset time. 2. Hm, I
guess you can chouse your option. 3. Also you can pick your choise". The lead chose: 2, the
watchdog becomes a queue of role runs (`scripts/lead_watchdog add|list|serve`) started when
their vendor is free, with no nested lead; 3, the bar in `.agents/roles/reviewer.md`, with
client input that harms the compositor always blocking and a non-blocking `follow-up:` list.

## Q-0028 (2026-12-06) No second vendor for reviews until 2026-12-10

For the human. Codex reached its weekly limit (paused until 2026-12-11 20:17 UTC); Gemini
answers HTTP 429 until about 2026-12-10. Every implementer now is Claude, and the reviewer
must come from another vendor, so nothing can be approved or merged for four to five days.
T-1021 (decorations) waits for its round 3 review in the role queue; T-1034 (popups) is
being written.

- A: keep the rule. Claude keeps writing tests and implementations in separate worktrees;
  reviews queue for Gemini and Codex and run when they return. Merges stop until then, and
  compositor branches will need conflict merges later.
- B (recommended): a temporary exception until Gemini or Codex returns: Claude Opus reviews
  Claude Sonnet's work with the same reviewer bar, and each task merged this way gets a
  Codex review after 2026-12-11; anything that review finds becomes a follow-up task.
- C: pause all work until a second vendor returns.

Recommendation: B. Opus has been a careful reviewer (T-1011 round 3 used a mutation to check
a test), and the later Codex audit keeps the two-vendor check.

Answer: (Human answer, in chat, 2026-12-09) Codex and Antigravity are unavailable; use the Claude
models for every role. The lead keeps B: Claude Opus reviews Claude Sonnet's work, and the Codex
audit runs whenever Codex returns.

## Q-0029 (2026-12-06) T-1015 tests cannot live in end_to_end_testing under the dependency rule

For the lead and the human. The brief puts both acceptance tests in
`crates/end_to_end_testing/tests/nested_session.rs`, and they need the headless host
(`Compositor`, `RunningCompositor::render_frame`) from `openlde_compositor`. A dev-dependency of
`openlde_end_to_end_testing` on `openlde_compositor` fails `cargo run -p code_style_check`:
`openlde_end_to_end_testing may not depend on openlde_compositor`. `allowed_for_tests` in
`tools/code_style_check/allowed_dependencies.toml` lists the opposite direction only
(`openlde_compositor = ["openlde_end_to_end_testing"]`), and that file is protected. The brief
note ("the harness takes the host's socket path and runtime directory, not the compositor type")
does not help: test 1 needs `render_frame`, which only `RunningCompositor` offers.

- A (recommended): add `openlde_end_to_end_testing = ["openlde_compositor"]` to
  `allowed_for_tests` (human approval, protected file). The tests stay where the brief puts
  them; the harness `NestedSession` stays in `end_to_end_testing/src` and knows no compositor type.
- B: move the two tests to `crates/session/tests/nested_session.rs`, where `openlde_compositor`
  is already a normal dependency and `openlde_end_to_end_testing` a dev-dependency, with the
  harness still in `end_to_end_testing/src`. Needs a lead edit of the brief, `tasks.json` and
  the acceptance test ids; the harness could not reuse `CARGO_BIN_EXE_openlde` any differently
  from today.
- C: the harness spawns a separate headless host process. There is no such binary; not viable.

The test author stopped before writing any test: committing either layout today would make
`scripts/check` red (A) or change the acceptance test ids without a decision record (B).
`scripts/smoke_test` is unchanged for the same reason, because its new line would run a test
file that does not exist.

Answer: (lead, nothing needed from the human) B: the tests move to `crates/session/tests/nested_session.rs`; the brief and tasks.json are updated.
Answer: (Human answer) B

Lead: `scripts/run_role` honours `OPENLDE_SAME_VENDOR_REVIEW=Q-0028` (no end date since the 2026-12-09 answer); each task reviewed this way gets a Codex review after 2026-12-11 (queued in .tools/role_queue.jsonl).

## Q-0030 (2026-12-06) Start M2 tasks that do not touch the compositor before the M1 gate?

For the human. While reviews wait for a second vendor (Q-0028), the ready work is all in the
compositor, where unreviewed branches pile up conflicts. Several M2 tasks only need the
crates that exist and touch no compositor code: colour, spacing and text tokens (T-2001 to
T-2003), the configuration file (T-2004), icon theme lookup and desktop entries
(T-2014, T-2015). The plan gates every M2 task on the M1 gate (T-1070).

- A (recommended): start those six early; they merge only after the M1 gate, so the gate
  still means what it says.
- B: keep the plan's order.

Answer: (Human answer) A

## Q-T1041-1 (2026-12-06) Step vocabulary for boot_to_background.toml

For the lead. `tests/scenarios/boot_to_background.toml` needs steps the documented vocabulary
(`launch`, `capture`, `expect`) does not cover: starting `openlde` from the tester session,
waiting 5 seconds, sending SIGTERM, and expecting a uniform background frame, a 1280x800
frame size, exit code 0 and the console back on the VT. I used `wait`, `signal` and the
properties `frame_uniform_colour`, `frame_size`, `process_exit_code` and `console_active`.

- A (recommended): the scenario runner task (T-1059 family) adopts these names and documents
  them in the `write-failing-test` skill.
- B: the lead renames them in the file when the runner's vocabulary is fixed.

Answer: (lead, nothing needed from the human) A: the scenario runner adopts these step names.

## 2026-12-07: pointer at the output centre in nested mode (T-1020)

Review round 1 follow-up 2 asks for the pointer at the output centre at startup. In nested mode the arrow then covers 155 pixels of the 400x300 window and `crates/compositor/tests/nested_resize.rs` (`window_stays_visible_after_the_host_window_shrinks`) fails on its exact pixel count. Options: (a) keep the centre only for DRM, as done now; (b) let the test exclude the cursor, which needs a lead or test author change. Recommendation: (a) now, since the nested host reports the pointer on the first motion anyway.

## Q-0032 (2026-12-07) Text styles: the UI kit export has no text, only outlines

For the human. T-2003 (text styles: families, sizes and weights) was to read them from
`app-refs/svg/UI Kit/Components.svg`, but that export turns every text into paths: it holds
no `<text>` element, font size or weight. `app-refs/json` has no text styles either.

- A (recommended): export the Figma text styles once more, either as a variables or styles
  JSON, or as an SVG with "Outline text" switched off, and put it in `app-refs/`. The test then
  compares tokens with the export, as for colours and metrics.
- B: the lead measures sizes from the outlined glyphs in the SVG (cap height of the Inter
  outlines) and records them in a research note; the test pins those values. Weights are
  guessed from stroke width, so medium and semibold could be confused.
- C: keep the sizes already used for title bars (13 px, weight 500) and define the rest as
  the implementation needs them, with no test against the design.

Recommendation: A; until then T-2003 waits and the other theme work goes on.

Answer: (Human answer) C.

## Q-0033 (2026-12-07) Implementer sessions without cargo on PATH

For the human. The T-1026 round 2 implementer session (claude-opus-5-5 through
`scripts/run_role`) had `CARGO_HOME=/home/oleg/.cargo` but no `/home/oleg/.cargo/bin` in
`PATH`, and calling `/home/oleg/.cargo/bin/cargo` directly or prefixing `PATH=` needed a
permission nobody could grant. `scripts/check` failed at the `tools` stage ("install Rust with
rustup"), so no build or test ran and the change stays uncommitted.

- A (recommended): `scripts/run_role` prepends `$CARGO_HOME/bin` to `PATH` before starting a
  role, so every adapter finds cargo the same way.
- B: allow `/home/oleg/.cargo/bin/cargo` in the Claude adapter's permission settings.

Recommendation: A, because it does not depend on one adapter's permission rules.

Answer: (Human answer) A.
Lead note: done; `scripts/run_role` puts `$CARGO_HOME/bin` (default `~/.cargo/bin`) first on
`PATH` for every role.

## Q-0034 (2026-12-07) The headless stop test binds its socket on the build disk (T-1073)

For the lead (a test change, so the test author). T-1073 measured where `RunningCompositor::stop`
spends its time (numbers on the compositor crate page). Every miss of the one-second deadline in
`compositor_stops_cleanly_when_asked` came from one step: `ListeningSocket`'s drop unlinking the
socket file under `CARGO_TARGET_TMPDIR`, which is on ext4. While other processes write and sync
files (a parallel `scripts/check` or `scripts/smoke_test`, I/O pressure "full" above 30 %), that
unlink waits for the filesystem journal for 87 to 615 ms and sometimes past the deadline: 3 misses
in 250 runs under a disk-write load, 16 in 200 while the main checkout's smoke test ran. CPU load
alone does not stretch it. The test requires the socket to be gone when `stop` returns, so no
change in `crates/compositor/src/` can move the unlink out of the deadline.

- A (recommended): the headless tests bind their sockets in a tmpfs directory, as
  `crates/session/tests/nested_startup.rs` already does with `tempdir()` under `/tmp`, or under
  `XDG_RUNTIME_DIR` like a session. The assertions and the one-second deadline stay.
- B: keep the location and accept rare misses while builds run in parallel.
- C: a decision record that raises the deadline; this does not remove the cause.

Recommendation: A, in a new test-author task for the tests that use `CARGO_TARGET_TMPDIR` for
sockets.

Answer: (lead, nothing needed from the human) A, recorded in ADR-0026: the headless tests bind
their sockets under a tmpfs directory; assertions and the one-second deadline stay.

## Q-0035 (2026-12-07) The nested tests share Mesa's shader cache on the build disk (T-1093)

For the lead (a test change, so the test author). T-1093 measured `openlde --nested` in
`nested_session_serves_a_client_and_exits_cleanly_on_sigterm` while a parallel `scripts/check`
built from a clean target directory (numbers on the session crate page): 9 failures in 1259
runs, one a missed 2 s exit, eight at startup (no answer to the client within 5 s, or no mapped
window). A `/proc` sampler caught the stalled threads in uninterruptible sleep on the ext4 build
disk, almost always in Mesa's shader cache under `~/.cache/mesa_shader_cache_db`. A read of
`mesa_cache.idx` waited up to 9 s for the filesystem journal, because a cache hit rewrites the
index. The other nested process waited for the cache's file lock. Mesa finishes its cache
writes when the process exits, which fits the exit that ended 20 ms after SIGTERM in `main` and
still took more than 2 s. It is the journal wait of ADR-0026 again, but through a file Mesa
picks, not the socket; the socket in `/tmp` never stalled. In 483 runs alternated with those
under the same load, the test process had `MESA_SHADER_CACHE_DISABLE=true` (the child inherits
it): 0 failures, 483 passes in a row. The session cannot set the variable for itself: `set_var`
is `unsafe` in edition 2024 and the workspace forbids `unsafe`. A real nested session should
keep its shader cache anyway.

- A (recommended): every test that spawns `openlde --nested` sets
  `MESA_SHADER_CACHE_DISABLE=true` on the child, next to `LIBGL_ALWAYS_SOFTWARE=1`:
  `crates/session/tests/nested_startup.rs`, `crates/end_to_end_testing/src/nested_session.rs`,
  `crates/compositor/tests/nested_drop.rs` and `nested_resize_support/hosted_run.rs`. An
  amendment to ADR-0026 covers it; assertions and deadlines stay.
- B: point `MESA_SHADER_CACHE_DIR` at the test's runtime directory instead. Tests would no
  longer share a cache file, but each run fills a cold cache on a nearly full `/tmp`.
- C: export the variable for the whole test run from `scripts/test` and `scripts/check`
  (protected, needs the human). This also covers in-process EGL but not a bare `cargo test`.

Recommendation: A, as a test-author step of T-1093; the implementation needs no change.

Answer: (lead, nothing needed from the human) A, recorded as an amendment to ADR-0026: tests that
spawn `openlde --nested` set `MESA_SHADER_CACHE_DISABLE=true` on the child.

## Q-0036 (2026-12-09) Keep the failing check log of a rejected role run

On 2026-12-07 the guard rejected T-1095's second test author run (20261207-181244) with
"scripts/check is red: FAIL tests 161s, full log: target/check/tests.log". By the time the lead
looked, later checks had overwritten that log and no transcript was saved, so the failing test
cannot be named. The most likely cause is load: T-1050's test author was running at the same
time, and the tree still had the exit wait that ADR-0027 fixes. That is still a guess.
`scripts/guard_role_result` is protected, so the change needs your approval.

- A (recommended): when the guard finds the check red, it copies `target/check/` to
  `target/role_runs/<run_id>/check/` and writes that path into the ledger line. That is a few KB
  per rejected run.
- B: keep the full role transcript (stdout of `claude -p` / `codex exec`) for every run under
  `target/role_runs/<run_id>/`. This is more data but also shows what the agent saw.
- C: leave it as is; the lead reruns the check and records any unexplained red as a guess.

Recommendation: A.

Answer: (Human answer) A.
Lead note: done; on a red check the guard copies `target/check/` to
`target/role_runs/<run_id>/check/` and names that path in the ledger's guard text.

## Q-0037 (2026-12-09) T-1100: the dark-by-default compositor test lives in its own file

The brief and `tasks.json` name `crates/compositor/tests/decorations.rs::server_side_title_bar_is_dark_by_default`.
`decorations.rs` is at the 300 line limit (rule 6), so the test author put the new test in
`crates/compositor/tests/decoration_scheme.rs` under the same name. Only the lead edits `tasks.json`.

- A (recommended): the lead changes the acceptance path in `tasks.json` to
  `crates/compositor/tests/decoration_scheme.rs::server_side_title_bar_is_dark_by_default`.
- B: split `decorations.rs` by responsibility in a later task and move the test then.

Recommendation: A. Nothing blocks the implementer.

Answer: (lead, nothing needed from the human) A, done in tasks.json and the brief.

## Q-0038 (2026-12-09) Let the session crate use the portal crate (ADR-0034)

For the human. ADR-0034 moves the portal backend into the openlde process, as you asked: only
the settings app stays a separate program. The session crate then has to use
`openlde_portal_backend`, and the crate dependency rules forbid that today. The rules live in
the protected `tools/code_style_check/allowed_dependencies.toml`; the lead may not change them
without you. Needed only when T-2038 starts (M2, after the M1 gate).

- A (recommended): add `"openlde_portal_backend"` to the `openlde_session` list in
  `tools/code_style_check/allowed_dependencies.toml`. You can make the one-line edit yourself, or
  answer A and the lead makes exactly that edit.
- B: keep the rule; the portal stays a separate program (against ADR-0034).

Answer: (Human answer, in chat) A. The lead added `"openlde_portal_backend"` to the `openlde_session` list.

## Q-0039 (2026-12-09) T-1099: warning without a launcher, and non-Latin layouts

1. The brief wants a logged warning when Super+Return has no launcher, but `openlde_compositor`
   has no `tracing` dependency and its `Cargo.toml` is not among the brief's files. The warning
   goes to standard error, so it is not in the session log file. The session itself logs a
   `tracing` warning at startup when no terminal is installed, which is the only way a real
   session gets no launcher.
2. Chords match the keysym of the active layout group, so Super+Q does nothing while a
   non-Latin group (for example `ru`) is active.

- A (recommended): a follow-up task adds `tracing` to the compositor for the warning, and makes
  chords fall back to the key's Latin keysym.
- B: keep both as they are.

Recommendation: A. Nothing blocks T-1099.

Answer: (lead, nothing needed from the human) A: follow-up T-1107.

## Q-0040 (2026-12-09) T-1103: the Sublime Text quit does not reproduce

The test author ran Sublime against a headless openLDE (scripted menus and 3000 random input
steps, about 450 popups) and it never quit. A client that provokes `surface missing from known
popups` stays connected, so that line is not what ends the session. No acceptance test was
written, because the brief names it after a cause that is not known. Details:
`docs/research/sublime-popups.md`.

One real defect was found: a menu opened right after the previous one is destroyed loses keyboard
focus to the window.

- A (recommended): the human reproduces once and keeps the client's trace. In `scripts/run_nested`,
  with the usual profile, start
  `WAYLAND_DEBUG=1 /opt/sublime_text/sublime_text --multiinstance 2> ~/sublime-trace.log`
  from a terminal inside openLDE, use it until it quits, then say what was done last and what
  `echo $?` prints. The trace can hold file names and typed keys, so look through it before
  sharing. The lead opened T-1108 for the focus defect.
- B: narrow T-1103 to the focus defect, with its test, and reopen the quit only if it recurs.
- C: close T-1103 as not reproducible.

Recommendation: A.

Lead note: T-1103 waits for this trace (status blocked); T-1108 fixes the focus defect meanwhile.

Answer: (Human answer) A.

Lead note: T-1103 stays blocked until the human has made the trace.

## Q-0041 (2026-12-09) T-1105: the implementer cannot copy the two Noto Sans files

The brief says to copy `NotoSans-Regular.ttf` and `NotoSans-Medium.ttf` from
`/usr/share/fonts/truetype/noto/`. The implementer's sandbox only reaches the worktree, so `cp`
was refused. No branch and no worktree file holds them. Without the two files the painter cannot
be changed, because `include_bytes!` needs them at compile time.

- A (recommended): the lead or the human copies them into the T-1105 worktree and commits them,
  then runs the implementer again. In
  `target/worktrees/T-1105`:
  `cp /usr/share/fonts/truetype/noto/NotoSans-Regular.ttf /usr/share/fonts/truetype/noto/NotoSans-Medium.ttf assets/fonts/noto-sans/`
  Their licence sidecars are already committed there.
- B: allow the implementer role to read `/usr/share/fonts/truetype/noto/` (changes how roles are
  started, so it needs the human's approval).
- C: download the two files from the Noto project (not the source the brief names, and the
  version could differ from the one KDE draws with).

Recommendation: A.

Answer: (lead, nothing needed from the human) A: the lead copied both files from fonts-noto-core into assets/fonts/noto-sans/.

## Q-0042 (2026-12-09) Let the guard skip journal-only commits when it checks the baton

For the human. `scripts/guard_role_result` (protected) rejects a role run unless the baton
changed in the last commit. Agents often end with a commit that only appends to the journal,
after the commit that updated the baton. The work is fine, but the run is rejected: today that
happened to the test authors of T-1097, T-1100, T-1095 and T-1108 (twice), and each time the lead
refreshed the baton by hand and restarted the rest of the pipeline.

- A (recommended): in `process_problems`, step back from HEAD over commits that change only
  files under `docs/state/journal/`, and require the baton in the first commit that changes
  anything else (or in the working tree, as now). About eight lines; nothing else changes.
- B: keep the check; agents are told again to update the baton in their last commit.

Answer: (Human answer) A.

Lead note: done in `scripts/guard_role_result`: the baton must be in the last commit that changes anything outside `docs/state/journal/` (or uncommitted); a run of only journal commits is still rejected.

## Q-0045 (2026-12-09) T-1104: the compositor cannot maximize a window yet

The brief's `maximized_window_corners_are_square` needs a maximized window, but maximizing is T-1029
(status todo), and T-1104 does not depend on it: `maximize_request` in the compositor only answers
with an unchanged configure. The test asks through `xdg_toplevel.set_maximized`, expects a frame as
wide as the output and square corners, and is ignored under T-1104.

- A (recommended): move the test to T-1029. The T-1104 implementer rounds the corners and leaves
  this test ignored; the lead records the move in a decision record, changes the ignore text to
  T-1029 and adds the test to T-1029, which then has to square a maximized window's corners.
- B: make T-1104 depend on T-1029. The test stays as it is, but rounded corners wait for maximize.
- C: the T-1104 implementer also honours the client's maximize request (state, size, position),
  taking over part of T-1029.

Recommendation: A.

Answer: (lead, nothing needed from the human) A, ADR-0037: the test moves to T-1029.

## Q-0044 (2026-12-09) T-1104: the rounded host window turns an existing nested resize test red

`crates/compositor/tests/nested_resize.rs::window_stays_visible_after_the_host_window_shrinks` fails:
it counts 119992 green pixels instead of 400 x 300 = 120000. The nested compositor is a server-side
decorated window on an openLDE test host, so the host now rounds its bottom corners. After the host
window shrinks, the probe window sits flush in one bottom corner, and the 5 px mask takes 8 of its
pixels. The probe itself negotiates no decoration and is not clipped. With `corner_radius` set to 0
the test passes. The implementation is commit `ff70c4c`, set aside on the task branch by `a6dbe3e` so that
HEAD stays green; `git revert a6dbe3e` brings it back. The behaviour is the one the brief asks for, and implementers cannot edit tests.

- A (recommended): the lead records a decision record and runs the test author, in the same second
  step that renders the PNGs, to let the test allow for the host's corner (accept a count from
  400 x 300 - 8 to 400 x 300).
- B: the nested backend asks its host for no server-side decoration. The test would pass unchanged,
  but `scripts/run_nested` would lose its title bar on the host desktop.

Recommendation: A.

For the lead: `main` already has a different Q-0042 (guard and journal-only commits), so the
maximize question above needs a new number when this branch is merged.

Answer: (lead, nothing needed from the human) A, ADR-0037: the test accepts 400 x 300 - 8 to 400 x 300.

## Q-0046 (2026-12-09) T-1098: a hung publisher leaves the withdrawal no time

The brief says the guard waits for the publisher until one second has passed and then runs the
withdrawal "with what is left of that second", and also that a publisher still running at the
deadline is left to finish while "the withdrawal runs anyway". With a publisher that is still
running at the deadline nothing is left, so a bounded withdrawal is killed right after it starts
and may unset nothing. No acceptance test requires the withdrawal to finish in that case.

- A (recommended): the guard keeps part of the second for the withdrawal: it waits for the
  publisher for at most 800 ms and gives the withdrawal the rest, at least 200 ms. The exit is
  still delayed by at most one second.
- B: as written. A hung publisher usually means a hung user manager, where the withdrawal would
  fail too.

Recommendation: A. `hung_publisher_delays_exit_at_most_one_second` accepts both (it requires a
delay from 500 ms to 1.5 s).

Implementer, 2026-12-09: unanswered at implementation time, so the code follows B (the brief as
written). Choosing A changes only the deadline passed to `await_publisher` in
`crates/session/src/published_environment.rs`, and the matching sentences on the crate page.

Answer: (lead, nothing needed from the human) A, as follow-up T-1112 (800 ms for the publisher, at least 200 ms for the withdrawal).

## Q-0048 (2026-12-09) T-1106: the "maximized and fullscreen have no shadow" test needs T-1029 and T-1033

`crates/compositor/tests/window_shadows.rs::fullscreen_and_maximized_windows_have_no_shadow` is an
acceptance test of T-1106, but the compositor cannot maximize (T-1029) or fullscreen (T-1033) yet,
and T-1106 depends on neither. The test is written and marked `#[ignore = "T-1033: ..."]`, so
T-1106 can finish with its other tests. It also needed `TestClient::request_fullscreen` in
`end_to_end_testing`, which is not in the brief's file list.

- A (recommended, as in ADR-0037): the lead records a decision, moves the test to the acceptance
  tests of T-1033 (which depends on T-1029) and adds T-1106 to its dependencies. T-1033 then has to
  leave maximized and fullscreen windows without a shadow.
- B: T-1106 depends on T-1029 and T-1033; the test author marks the test `T-1106`. Shadows wait for
  both, although the human called them important.

Recommendation: A.

Answer: (lead, nothing needed from the human) A, ADR-0038: the test moves to T-1033.

## Q-0047 (2026-12-09) T-1106: shadows turn three older render tests red

`crates/compositor/tests/render_windows.rs` (`window_pixels_appear_at_its_position`,
`upper_window_covers_lower_window`, `unchanged_frame_reports_no_damage`) expects the plain
background everywhere outside its windows. Those windows are client-side and their window geometry
fills the surface, so ADR-0035 gives them a shadow (background 18,22,28 reads 18,22,27 beside
them). The brief did not foresee it, and implementers cannot edit tests.

- A (recommended): the lead records a decision and the test author opens these tests' windows with
  a `window_geometry` inset from the surface, which casts no shadow. The assertions stay as they
  are. Expected to pass, not tried.
- B: the tests allow darker pixels within the shadow's reach, which weakens them.

Also for the lead: `main` already has a Q-0046 (T-1098), so this branch's Q-0046 needs a new number
when it is merged.

Recommendation: A.

Answer: (lead, nothing needed from the human) A, ADR-0038: inset window geometry, assertions unchanged.

## Q-0051 (2026-12-10) T-1115: acceptance test 1 reaches a session test the brief does not list

Acceptance test 1 covers every `crates/*/tests/` file, but "Files that may change" lists only the
`end_to_end_testing` and `compositor` tests. `crates/session/tests/nested_startup.rs` declared its
own `MAPPING_TIMEOUT` of 5 s, a window wait, so the test could not pass without changing it, and
implementers cannot edit tests.

- A (recommended, done): the test uses `OPEN_WINDOW_DEADLINE` (4 s), the value measured for the
  same wait (nested window map, at most 1.79 s under load). The bound is 1 s tighter.
- B: restore the 5 s and narrow the acceptance test to the compositor tests, through a decision
  record.

The scan treats a `Duration` constant as an event or window wait when its name contains `EVENT`,
`WINDOW` or `MAPPING` and ends in `TIMEOUT`, `DEADLINE` or `WAIT`. It leaves these shorter waits
alone: `FRAME_DEADLINE` (1 s, `cursor.rs`, `frame_timing.rs`), `QUIT_TIMEOUT` (1 s,
`shortcuts.rs`) and the inline 1 s in `headless_startup.rs`. None was measured under load.

Recommendation: A, and a follow-up task only if one of the 1 s waits fails under load.

Answer: (lead, nothing needed from the human) A.

## Q-0052 (2026-12-10) T-1115: a new script in `scripts/` needs the protected adapters regenerated

`scripts/sync_agent_adapters` allows every file of `scripts/` in `.claude/settings.json`. With
`scripts/measure_test_deadlines` added, `scripts/check` fails at `adapters` with "adapter out of
date: .claude/settings.json". That file is protected, so the implementer did not regenerate it.
The script is at `tools/measure_test_deadlines` for now, where it runs unchanged and the check is
green. It has no executable bit, because `chmod` needed an approval in the unattended session.

- A (recommended): move it to `scripts/measure_test_deadlines`, set the executable bit, run
  `scripts/sync_agent_adapters`, and change the path in
  `docs/research/exit-deadlines-under-load.md`. This lets agents run it without a prompt: it
  starts two heavy build loops and writes only under `target/`.
- B: keep it in `tools/` (set the executable bit only). No adapter changes; the brief's path is
  not met, and the script is outside the directories the no-comments check reads.

Recommendation: A, with the lead's or the human's approval for the adapter change.

Answer: (lead, nothing needed from the human) B: the script stays in `tools/`, executable; a measuring tool does not need a standing agent permission, so the protected adapters stay as they are. Checked by hand: no comments.

## Q-0053 (2026-12-10) T-2051: is a unary minus allowed as an exponent (`2^-1`)?

The brief orders unary minus below `^` and does not say whether `2^-1` is an expression. The
acceptance tests do not decide it: they use `0^(0-1)` and never put `-` directly after `^`.

- A (recommended): yes, `2^-1` is `0.5`, as in mathematics.
- B: no, it is malformed and `from_text` returns `None`; the user writes `2^(-1)`, which is
  itself only a bare negative number in parentheses.

Recommendation: A.

Implementer, 2026-12-10: unanswered at implementation time, so the code follows A. Choosing B
changes only `power` in `crates/shell_interface/src/arithmetic_parser.rs` and one sentence on the
crate page.

Answer: (lead, nothing needed from the human) A: `2^-1` is 0.5, as on any calculator; follow-up T-2056 pins it with a test.

## Q-0054 (2026-12-10) T-1118: which pixel is "(2, 2) in" from a bottom corner?

The brief's second acceptance test names the pixel (2, 2) in from a bottom corner and says the
5 px mask covers it partly. Counted from 0, as the test helpers count insets, `CornerMask`
covers (2, 2) fully; the partly covered diagonal pixel is (1, 1), the second one in on each axis.

- A (recommended): read "(2, 2)" as counted from 1, so the test samples inset 1. This keeps the
  test's name and the brief's reason true.
- B: sample inset 2, a fully covered pixel, and drop "partly covered" from the name and brief.

Recommendation: A. The test follows A.

Answer: (lead, nothing needed from the human) A: the partly covered diagonal pixel at inset 1, which is what the brief meant.

## Q-0055 (2026-12-10) T-1114: all three acceptance tests pass before the tidy-up

For the lead. The tests are committed on the assumption A.

The task changes no behaviour, so none of the three tests has a failing state on the current code.
Each one was shown to fail on its assertion with a temporary break of the production code (see the
journal).

- A (recommended): keep them without `#[ignore]`, as in T-1096 and T-1097, so `scripts/check` runs
  them while the implementer changes `shadow_quads.rs`.
- B: mark them ignored as the role's text says; the lead removes the markers afterwards.

Recommendation: A.

Answer: (lead, nothing needed from the human) A: tests for a behaviour-preserving change run from the start, as in T-1096 and T-1097.

## Q-0056 (2026-12-10) T-1101: where acceptance test 2 lives, and what the task can change at run time

For the lead. The tests are committed on the assumption A.

`VisibleState` is private and the brief allows no public interface change, so no test in
`crates/compositor/tests/` can observe it. Test 2 therefore is the unit test
`crates/compositor/src/visible_state/tests.rs::destroyed_cursor_surface_changes_the_visible_state`.
`tasks.json` and the brief still name `tests/cursor.rs`. Test 1 is where they say; it passes on the
current code (the `drawn_status` fallback already exists), so it carries no `ignore` (as Q-0055).
Both use the new `TestClient::destroy_cursor_surface` in `crates/end_to_end_testing`, which is not
in the brief's file list.

- A (recommended): keep the unit test and correct the path in `tasks.json` and the brief.
- B: add a public query for the visible state, so the test can move to `tests/cursor.rs`.

Two things found on the way, neither tested:

- DRM probably redraws after the destruction already: `BackendLoop::serve` sends
  `CONTENT_CHANGED` after every client dispatch, and `DrmDisplay` redraws all screens on it. By
  reading the code, follow-up 2 of the T-1089 review is not a visible bug; comparing
  `drawn_status` only makes `VisibleState` truthful. Not tried on DRM.
- Themed cursors seem to be drawn with red and blue swapped: the fixture arrow `0xffff0000` (red)
  is captured as `[0, 0, 255, 255]`. `memory_image.rs` uploads xcursor's `pixels_rgba` as
  `Abgr8888`; those bytes appear to be the file's ARGB words unchanged (`Argb8888`, which anvil
  uses). Recommendation: a small bug task with a colour test.

Recommendation: A.

Answer: (lead, nothing needed from the human) A, recorded in ADR-0040. The red and blue swap of themed cursors is T-1122.

## Q-0059 (2026-12-10) Claude's weekly limit is reached until Sunday: may the roles use Gemini until then?

For the human. The Claude command line that runs the roles reports "You've hit your weekly
limit · resets Dec 13, 5am (Europe/Kyiv)", which is 2026-12-13 03:00 UTC. While it was limited,
`scripts/run_role` fell back to Antigravity (Gemini) on its own: T-1123's three roles and
T-1124's test author and implementer ran on Gemini. Their work looks sound: T-1123's analysis is
precise, and T-1124's design is the safe one its brief proposed. The standing direction
(2026-12-09) is Claude for every role, because Antigravity was then unavailable, so the lead has
held Antigravity back in `.tools/vendor_limits.json` until this is answered. Codex stays limited
until 2026-12-11 20:17 UTC.

- A (recommended): until Claude resets, every role may use Gemini through Antigravity
  (reviewer: `gemini-4-carbon-high`, the strongest). The lead reads each diff before merging and
  holds back any task on the compositor thread or the renderer for a Claude review after the
  reset. Work continues at about the usual pace.
- B: wait for Claude. The lead only plans and writes briefs until Sunday 03:00 UTC; T-1123 and
  T-1124 wait for their Claude reviews.

Recommendation: A.

Answer: (Human answer) A.

## Q-0060 (2026-12-10) `scripts/run_role` misreads Claude's weekly reset date

For the human, because `scripts/run_role` is protected. `claude_reset` understands "resets 5am
(Europe/Kyiv)" but not "resets Dec 13, 5am (Europe/Kyiv)", so it records a pause of one hour and
tries Claude again every hour until the real reset. The lead set the real reset in
`.tools/vendor_limits.json` by hand this time.

- A (recommended): let the lead change `claude_reset` to also read an optional month and day,
  with a test in `scripts/test_guards`.
- B: leave it; the lead corrects the limits file by hand when it happens.

Recommendation: A.

Answer: (Human answer) A.

Lead note: done 2026-12-10; `scripts/test_guards` reads seven reset messages.

## Q-0061 (2026-12-10) T-1064: adding `scripts/install_developer_session` requires updating the protected adapters

For the lead and the human. `scripts/sync_agent_adapters` adds every executable under `scripts/` to
`.claude/settings.json`, and `scripts/check` fails at `adapters` when `.claude/settings.json` is
out of date (as in Q-0013 for `scripts/build_vm_image` and Q-0052 for `measure_test_deadlines`).
`.claude/settings.json` is protected, so neither the test author nor the implementer can regenerate
it. The test author therefore wrote `crates/end_to_end_testing/tests/developer_install.rs` without
creating a stub script, keeping `scripts/check` green for step 1; the implementer will hit the
`adapters` check as soon as it adds `scripts/install_developer_session`.

- A (recommended): authorize regenerating `.claude/settings.json` via `scripts/sync_agent_adapters`
  for `scripts/install_developer_session` (as in Q-0013). With `--prefix <temp>`, the script needs
  no `sudo`, and unattended agent sessions have no TTY for `sudo` anyway.
- B: exclude `scripts/install_developer_session` in `scripts/sync_agent_adapters` (protected), so
  the script stays at `scripts/install_developer_session` without giving agents standing permission
  to run it.
- C: move the script out of `scripts/` (for example `tools/install_developer_session`, as in
  Q-0052) and update the brief and acceptance tests.

Recommendation: A (or B if you prefer agents not to have standing permission for an installer
script that can call `sudo` against `/usr/local`).

Answer: (lead, nothing needed from the human) C, as in Q-0052: the script becomes `tools/install_developer_session`. The protected adapters stay as they are, and no agent gets a standing permission to run an installer that can call `sudo`.

## Q-0062 (2026-12-13) `scripts/check` is red at `roadmap`: T-1127 has `"crate": "none"`

Commit 9bc947f added T-1127 with `"crate": "none"`, which `scripts/check_roadmap` rejects
(`unknown crate or area 'none'`). Every branch from that commit is red, and only the lead edits that
field, so the T-1126 test author did not change it.

- A (recommended): set it to `packaging`, one of the areas the script accepts (the task changes
  `tools/install_developer_session` and `README.md`).
- B: set it to `end_to_end_testing`, where its acceptance tests live.

Recommendation: A, on main, then bring it into the T-1126 branch.

Answer: (lead) A, b48e686 set T-1127's crate to `packaging` on main.

## Q-0062 (2026-12-13) `scripts/check` is red at `roadmap`: T-1127 has the crate `none`

For the lead. Commit 9bc947f on `main` added T-1127 with `"crate": "none"`, which
`scripts/check_roadmap` rejects (`T-1127: unknown crate or area 'none'`). Every branch that
merges `main` is red at that stage, so the later stages do not run. Only the lead edits
`tasks.json`, so T-1119 step B left it.

- A (recommended): give T-1127 a crate or area that `scripts/check_roadmap` knows.
- B: teach `scripts/check_roadmap` the value `none` (protected, needs the human).

Recommendation: A.

## Q-0063 (2026-12-13) T-1127: test name, `TryExec` quoting and `%` in a prefix

For the lead; nothing waits for an answer.

1. The brief and `tasks.json` name the test `exec_path_with_a_space_is_quoted`, which the
   `full-names` rule rejects (`exec` -> `execute`). The test is written as
   `execute_path_with_a_space_is_quoted`. Recommendation: rename it in both files.
2. The brief says to write `Exec` and `TryExec` quoted. The Desktop Entry specification quotes
   only `Exec`; `TryExec` is a plain `string`, and GLib 2.84 rejects an entry with a quoted one.
   - A (recommended, what the test requires): `TryExec` is the path as it is.
   - B: quote it as the brief reads, which hides the session from GLib-based readers.
3. For a prefix with `%` the specification wants `%%` in `Exec`, but GLib 2.84 does not collapse
   it when it looks for the program and rejects such an entry if `TryExec` is absent. Whether
   login screens collapse it when starting the session is not verified.
   - A (recommended, what the test requires): follow the specification.
   - B: the installer refuses a prefix with `%` (changes the acceptance test).


Answer: (lead) 1 done (cc53b54). 2 A: `TryExec` is the plain path. 3 A: follow the specification; a prefix with `%` is rare enough to leave unverified.

## Q-0064 (2026-12-13) T-1046: the brief's test name `invalid_dmabuf_params_are_rejected`

For the lead; nothing waits for an answer.

The brief and `tasks.json` name the test `invalid_dmabuf_params_are_rejected`, which the
`full-names` rule rejects (`params` -> `parameters`). The test is written as
`invalid_dmabuf_parameters_are_rejected`. Recommendation: rename it in both files.

Answer: (lead) done in the brief and `tasks.json`.

## Q-0065 (2026-12-13) T-1128 remaining review fixes need scope changes

For the lead. The brief permits neither `crates/compositor/src/output_registry.rs`, which hard-codes
60 Hz, nor a dependency and manifest change needed to construct `drm_mode_modeinfo` safely. The
first modeset happens after `DrmScreen::light`, through `drm_display.rs`, also outside the brief.

- A (recommended): authorize those files and an appropriate DRM raw-mode dependency, then implement
  and test the fallback, initial commit retry and client refresh propagation.
- B: revise the task contract to provide another safe implementation within the allowed files.

Recommendation: A. The current `drm::control::Mode` exposes no safe timing constructor except
conversion from the raw FFI type.

Answer: (lead) A. The task may change anything in `crates/compositor/src/` (including
`output_registry.rs` and `drm_display.rs`), `crates/compositor/Cargo.toml` and `Cargo.lock`, and
add `drm-ffi = "0.9"` (MIT, already in the lock through Smithay's `drm` 0.14) to build the
1280x720 CVT fallback as `drm::control::Mode::from(drm_mode_modeinfo { .. })`. A screen whose
modes are all refused stays dark and the others still light. (Renumbered from a duplicate Q-0064.)

## Q-0066 (2026-12-13) T-1091: the theme crate is not in the task's files

For the lead; the implementer needs the answer.

`TitleBarTokens` has `title_text` (`text/primary`) and `button_glyph` (`icon/default`) only. The
painter needs `text/secondary` and `icon/strong` too, and may not use literal colours, but
`crates/theme/src/` and `docs/architecture/crates/theme.md` are not in the files of T-1091.

- A (recommended): add both to the brief and `tasks.json`. The implementer adds the two tokens;
  `title_text` and `button_glyph` keep their values, which `theme/tests/decoration_tokens.rs`
  checks. The T-1091 tests hard-code the design values and name no new accessor.
- B: a theme task first.

The test author also added ADR-0045 (the titled snapshot changes) and a test for the brief's
Notes, `title_bar_actions.rs::window_opening_and_closing_under_a_resting_pointer_takes_and_returns_it`,
which already passes and is therefore not ignored.

Acceptance test 1 is written as `inactive_title_bar_has_a_dimmed_title_and_buttons`, because the
`full-names` rule rejects `dims` (`dims` -> `dimensions`). Recommendation: rename it in the brief
and `tasks.json`.

Implementer (2026-12-13): everything that needs no new token is done; the question is still open.
Acceptance tests 1 and 2 fail on one value only, the inactive title, which needs
`text/secondary`. Active button glyphs use `title_text()` as a stand-in, because its value equals
`icon/strong`. With option A, what remains is the two tokens, two colour choices in
`title_bar_painter.rs` and one sentence on each crate page.

Answer: (lead) A: `crates/theme/src/`, `crates/theme/tests/` (test author) and `docs/architecture/crates/theme.md`
join the task's files; the implementer adds the two tokens. The test name is renamed in the brief and
`tasks.json`. (Renumbered from a duplicate Q-0065.)

## Q-0068 (2026-12-13) T-1129: what the acceptance tests do not cover

For the lead; nothing waits for an answer.

`a_scaled_output_reports_its_logical_size` as the brief words it (a headless output at a literal
1.5) passes before any implementation: the headless backend already handles fractional scale. It
now takes its scale from `automatic_scale(2880, 1620)`, so it fails until the rule exists; the
logical size and drawing assertions are regression guards.

No automated test reaches the DRM backend. Besides the mode source and the `OutputRecord` named in
the brief, `drm_screen.rs::draw` passes `1.0` to `render_list` and offsets elements by the logical
origin, so both need the output's scale too.

- A (recommended): the implementer changes `draw` with the other two places, the reviewer checks
  it, and the manual check on the laptop confirms it.
- B: add a follow-up task for a scaled `vm-scenario`.

Recommendation: A.

Answer: (lead) A, done: `drm_screen.rs` draws with the output's scale (0f69215); the manual check on
the laptop confirms it. (Renumbered from a duplicate Q-0066.)

## Q-0067 (2026-12-13) T-1129: clients are not told which scale to draw at

For the lead; nothing waits for an answer.

The brief says applications get `wl_output.scale` 2 and are drawn downscaled. The scale is
advertised, but the compositor never calls `Output::enter`, so no client receives
`wl_surface.enter` (or `preferred_buffer_scale`). Toolkits that choose their buffer scale from the
outputs a surface is on keep 1, so at 150 % they are stretched and look soft. Sizes are right.
This was so before T-1129 for scaled headless and nested outputs; T-1129 is the first time a real
screen is scaled. Found by reading the code, not tried with a toolkit.

- A (recommended): a follow-up M1 task, before the manual check on the laptop or right after it,
  that sends enter and leave and the preferred buffer scale for mapped surfaces and popups.
- B: leave it to T-6008 (wp-fractional-scale).

Recommendation: A.

Answer: (lead) A, done inside T-1129 (review round 1 and acceptance test 4): surfaces get
`wl_surface.enter` and `preferred_buffer_scale`.

## Q-0069 (2026-12-13) T-1088: two public test seams (test author)

For the lead; nothing waits for an answer.

The T-1088 brief says "Public interface: No change", but its acceptance tests are integration
tests and could not reach the behaviour through the existing interface. The failing tests add two
public items, both listed on the compositor crate page:

- `FrameFailures` (`failed() -> bool`: draw another frame; `succeeded()`), the retry policy, in
  the way `modes_in_order` exposes the mode choice.
- `RunningCompositor::present_output(identifier)`, the headless stand-in for one screen's page
  flip.

No test can reach the DRM code, so the reviewer has to check by reading that the DRM backend uses
`FrameFailures`, that each screen's page flip feeds back for its own output, and that a first
modeset deferred until libseat activation still goes through the mode retry (task note).

- A (recommended): accept the two items and correct the brief's "Public interface" section.
- B: redesign the tests around another seam.

Recommendation: A.

Answer: (lead) A: `FrameFailures` and `RunningCompositor::present_output` are public, as
`modes_in_order` is; the brief says so. For review round 1 item 3, the headless backend uses the
same retry path as DRM (FrameFailures and the retry timer), so a test can inject a render failure
and see the retry draw. (Renumbered from Q-T1088-1.)

## Q-0070 (2026-12-13) T-1088: a third public test seam, to inject a render failure (test author)

For the lead; nothing waits for an answer.

Q-0069 says a test can inject a render failure into the headless backend, but the brief's two
public items cannot do it: no public call makes a draw fail once and succeed later. The round 2
tests add `RunningCompositor::fail_frames(identifier, count)`: the next `count` frames of that
headless output fail to render. It is a stub now, listed on the compositor crate page.

- A (recommended): accept it and add it to the brief's "Public interface" section.
- B: redesign the retry tests around another seam.

Recommendation: A, so that review item 4 does not come back for this item.

Answer: (lead) A: `RunningCompositor::fail_frames(identifier, count)` is public too; the brief says so.

## Q-0071 (2026-12-13) T-1084: one test seam, and the cursor hotspot note has no test (test author)

For the lead; nothing waits for an answer.

1. The brief says "Public interface: No change", but its acceptance tests need a subsurface on a
   mapped window. The test client had no way to name a window's surface, so the tests add
   `TestWindow::surface() -> TestSurface` in `end_to_end_testing`, listed on its crate page.
   - A (recommended): accept it and say so in the brief.
   - B: write a raw Wayland client in the compositor tests, copying much of the test client.
2. The task's note from T-1129's review (`surface_outputs.rs` takes the pointer position as the
   cursor surface origin, ignoring the hotspot) is not one of the brief's acceptance tests, and
   no test was written for it. A test needs a client cursor with a buffer and a hotspot, and the
   client must report which outputs that surface entered; the test client does neither today.
   - A (recommended): make it its own task, with those test client calls in its brief.
   - B: fix it in T-1084 without a test.
   - C: add the calls and the test to this brief and run the test author again.

Answer: (lead, 2026-12-14) 1: A, the seam is accepted. 2: A, the hotspot is its own task, T-1132.

## Q-0069 (2026-12-13) T-1086: the nested session already exits on host loss, after a burst of errors

For the lead; nothing waits for an answer.

Measured with temporary harness bodies against a stopped headless host: today's `openlde --nested`
exits with status 0 in 10 to 20 ms, but first prints `Io error: Broken pipe` 36 to 126 times. All
lines appear inside one dispatch of the winit event source, before that source is dropped and
`StopOnDrop` stops the loop; no `CloseRequested` arrives. Which library prints them was not
identified. So `session_exits_when_the_host_goes_away` will pass once `NestedSession::wait_for_exit`
is implemented, with no compositor change, and nothing tests the goal "instead of printing
broken-pipe errors". The test waits `EXIT_DEADLINE` (4 s, ADR-0039), not the brief's 2 s.

- A (recommended): accept the exit test as the contract. The implementer makes the exit explicit
  (its own log line, not dependent on the source being dropped) and silences the burst only if a
  small change does it; otherwise it becomes a follow-up task.
- B: also require that no `Io error` line is printed. Needs a test-author round with a harness
  method that returns the session's standard error, and may need a dependency change that has not
  been looked into.

## Q-0072 (2026-12-13) T-1086: the broken-pipe burst needs a dependency line outside the brief

For the lead. T-1086 is blocked on this; the other acceptance tests pass.

The lines do not come from openLDE's dispatch of the host connection. winit-wayland
0.31.0-beta.4 starts its own thread, `pump_events mon` (seen in `/proc/self/task`), and
`wayland-backend` prints `Io error: Broken pipe` with `eprintln!` when its `log` feature is off.
Measured with temporary changes, all reverted:

- A second, silent connection to the host to notice its loss, then never calling or dropping
  winit's loop again: still 1062 to 1821 lines (the harness keeps the last 64 KiB, so the real
  number may be higher). The thread floods by itself. Dropping the loop is what ends the flood,
  which is why today's code prints far fewer (27 to 126 in the runs so far).
- Today's `openlde --nested` with one added line in `crates/compositor/Cargo.toml`, and no source
  change in the compositor: all five tests of `nested_session.rs` pass with `--include-ignored`.

      wayland-backend = { version = "0.3", features = ["log"] }

  `Cargo.lock` changes by two lines (`cargo --offline` is enough).

With the feature, `wayland-backend` reports through the `log` crate, and the session installs no
`log` logger, so its messages are dropped. That covers all of them, for the host connection and
for our own server side, in the DRM and headless backends too. The thread presumably still spins
until the process exits; that was not measured.

- A (recommended): allow `crates/compositor/Cargo.toml` and `Cargo.lock` in the brief and add the
  line. A follow-up task forwards `log` records to `tracing` with a rate limit, so the other
  `wayland-backend` errors come back without the burst.
- B: fix the loop upstream in winit and pin a patched revision. Keeps all messages, but is a
  larger dependency change.
- C: filter standard error through a pipe inside `openlde --nested`. No dependency change, but it
  needs file descriptor handling that can lose a panic message at exit.
- D: accept the burst, drop `host_loss_leaves_no_burst_of_broken_pipe_errors` through a decision
  record, and track it as a follow-up.

Follow-up (implementer, round 3, 2026-12-13): the source fix from the lead's diagnosis was made
(`e98efd45`) and does not change the burst. A temporary trace of one run showed 33 lines inside one
dispatch of the winit source, after the last handled host message and before the guard that sees the
source dropped, with none afterwards: openLDE makes no host call while they are printed. With the
guard the test found 32 and 45 lines. A change inside the brief's files that passes the test was not
found, so T-1086 is still blocked. Recommendation stays A (one line in
`crates/compositor/Cargo.toml` plus `Cargo.lock`, to be allowed by the lead in the brief).

Answer: (lead, 2026-12-14) A. The brief now allows `crates/compositor/Cargo.toml` and
`Cargo.lock` for the `log` feature of `wayland-backend` (no new crate; MIT). Forwarding `log`
records to `tracing` with a rate limit becomes its own task. Renumbered from Q-0070, which
main already uses for T-1088.

## Q-0074 (2026-12-13) T-1087: what the two acceptance tests can observe (test author)

1. Acceptance test 1 names a "fractional scale preference". openLDE does not advertise
   `wp_fractional_scale_manager_v1` (that is T-6008), so the test checks
   `wl_surface.preferred_buffer_scale`, the only preference a client gets today.
2. The brief puts `rescale_host` "beside `resize_host`", which does not exist; the host-side
   helper is `resize_toplevel`. A host window with a whole logical size and scale 3 is at least
   3 px wide, so it cannot produce the 1 px case. Test 2 therefore uses a headless output 1 px
   wide and `rescale_host(1.5)`, then `rescale_host(3.0)`. `rescale_host` must go through the
   same path as the nested host events (`follow_output`). The mode cannot change in this test.

- A (recommended): keep both tests as written; T-6008 adds the `wp_fractional_scale_v1` check.
- B: bring the fractional scale protocol into T-1087. It is no longer a small task.
- C: also add a `resize_host(width, height)` test helper, so test 2 can try a changed mode.

Answer: (lead, 2026-12-14) 1: A, `wp_fractional_scale_v1` stays in T-6008. 2: C, a
`RunningCompositor::resize_host(width, height)` test helper through the same path as the nested
host's resize events, so test 2 tries a changed mode at scale 3 and keeps the last valid one.
Test 1 must also see the scale change on a `wl_output` bound before the change, without
rebinding (review round 1 item 2). Renumbered from Q-0073, which T-1072 already uses.

## Q-0076 (2026-12-14) T-1087: what the event's scale cannot tell (implementer)

The round 4 direction is implemented: host input becomes an `InputAction` inside the winit
source callback, with the scale of the last resize delivered before it. Two cases remain.

1. Review round 3 item 1 is probably not fixed. It describes winit delivering the resize ahead
   of a motion it had already converted to pixels at the old scale. Converting at delivery
   time divides that motion by the new scale, as before, because the event carries no scale.
   The position is right again after the next motion. Not probed in this round.
2. Smithay's `Resized` carries 1 until winit reports a scale change (review round 1, 2x X11
   host). The source therefore keeps the window's creation scale until the reported value
   changes, so a 2x X11 host's first move to a 1x monitor is not followed.

- A (recommended): accept both for T-1087 and open one follow-up task that makes Smithay's
  winit backend report the window's real scale and logical pointer positions.
- B: patch or fork Smithay and winit inside T-1087. This changes the pinned dependency.
- C: discard pointer positions delivered in the same dispatch as a scale change. It also
  drops correctly converted motions, and clicks then use the position from before the change.

Answer: (lead, 2026-12-14) 1: A, accepted in ADR-0046, upstream follow-up T-1135. 2: fixed in
round 6 instead: the backend reads the host window's actual scale on every resize, so a 2x X11
host's first move to a 1x monitor is followed.


## Q-0073 (2026-12-13) T-1072: the briefed test cannot fail, and the brief's file list is stale (test author)

`compositor_keeps_serving_after_a_failed_client_insertion` passes on the unchanged code. A
connection that closes at once is still inserted without an error, and no public input was found
that makes `Display::insert_client` fail. It is written as briefed, but it only guards against a
regression. The logging is covered by a unit test,
`client_insertion::tests::a_failed_client_insertion_is_logged_as_a_warning_with_the_error`, which
gives `report_client_insertion` an `Err` and fails today.

The brief's "Files that may change" also needs updating. `compositor.rs` was at 298 of 300 lines,
so the stub is in the new `crates/compositor/src/client_insertion.rs`. The rename of
`RunningCompositor::signal` to `stop_sender` has nothing left to rename: the field is gone, and
`CompositorThread` holds `stop_request`.

- A (recommended): add `client_insertion.rs` to the brief's files, list the unit test as a second
  acceptance test (also in `tasks.json`), and drop the rename.
- B: keep the brief as it is and accept that the warning has no acceptance test.

Answer: (lead, 2026-12-14) A, and more for review round 1 item 1: the listener's per-connection
step becomes `accept_inserted_client(insertion) -> PostAction`, and its unit test proves a failed
insertion is logged and the listener keeps accepting. The brief lists `client_insertion.rs` and
`lib.rs` and drops the rename.

## Q-0077 (2026-12-14) T-1044: maximize is not there yet, and two tests differ from the brief's wording (test author)

`removing_headless_output_reconfigures_clients` needs a maximized toplevel, but the compositor
cannot maximize (T-1029, `todo`, not a dependency of T-1044). The test therefore uses a new
public seam, like `resize_toplevel`: `RunningCompositor::maximize_window(title)`, stubbed to do
nothing. It should maximize the window, through `WindowList::maximize`, on the usable area of the
output that holds the window, and send a configure with that size. The test drags the window to
the second output first.

- A (recommended): keep the seam, add it to the brief's public interface; T-1029 reuses the same
  internal step for client and button requests.
- B: make T-1044 depend on T-1029 and let the test send `xdg_toplevel.set_maximized` instead.

Two more things for the lead and reviewer:

- `an_output_connected_later_is_announced_to_bound_clients` passes on the unchanged code: the
  brief says `connect_output` already announces the global. It only guards against a regression.
- The brief says "the visible state reports" the pointer inside the first output, but
  `VisibleState` is private. `the_pointer_leaves_a_removed_output` instead compares rendered
  frames of the first output: after removal, the frame must show the cursor.

## Q-0077 (2026-12-14) T-1133: the broken-pipe test cannot pass once `wayland-backend` errors are logged (implementer)

For the lead. T-1133 is blocked on this. `nested_session.rs::host_loss_leaves_no_burst_of_broken_pipe_errors`
allows one line with `Broken pipe` (`MAXIMUM_BROKEN_PIPE_LINES = 1`). `winit_wayland::event_loop`
logs `Error dispatching event loop: ... Broken pipe` through `tracing` itself, so it never passes
through `LogBridge`. With the bridge installed, the `wayland_backend` error is a second line.

- With `repeats_per_window(5)` in `main.rs`, as briefed: five `wayland_backend` lines, fails.
- With `repeats_per_window(1)`: fails when `winit` also logs, 1 of 10 runs and once in the stop
  hook's `scripts/check`.

The implementation is commit e541e2c2, reverted right after so that HEAD stays green. To bring it
back, revert the revert and set the repeat count chosen here in `main.rs`.

- A (recommended): keep the briefed 5 and raise the test's limit to 6 through a decision record:
  five from `wayland-backend`, one from `winit`. That is still no burst.
- B: 1 repeat and a limit of 2. Every dependency record is then written once a second at most.
- C: keep the limit of 1 and have the session's subscriber drop the target
  `winit_wayland::event_loop`. `logging.rs` joins the brief's files, and every other dispatch error
  from `winit` is lost too.

Answer: (Human answer) A.

Answer: (lead, 2026-12-14) A: five repeats per window; ADR-0047 raises the test's limit to 6
(five from `wayland-backend`, one from `winit`). The implementation from e541e2c2 is restored.

## Q-0079 (2026-12-14) T-1132: ADR-0049 contradicts one acceptance test (implementer)

For the lead. T-1132 is blocked on this. ADR-0049 says
`cursor_outputs.rs::the_gap_in_a_cursor_tree_does_not_choose_its_frame_callback_output` holds
unchanged, but it cannot. The pointer rests at (1290, 100), on TEST-2 (x 1280 to 2560). The root
is at x 1260 to 1276 on TEST-1 and the badge at x 1300 to 1308 on TEST-2. The test presents
TEST-1 and expects the root's frame callback; under ADR-0049 only a frame of TEST-2 completes it.
The implementation follows ADR-0049, so this test fails and `scripts/check` is red.

- A (recommended): keep ADR-0049, correct its Consequences and have the test author change the
  test to present `OutputIdentifier::new(2)`, renamed to say that the pointer's output paces the
  cursor. Also assert that presenting TEST-1 alone leaves the callback pending, so the test tells
  the two rules apart. The implementation needs no further change.
- B: go back to drawn-area scoring (commit 8d98ea6c) and fix round 5 item 1 by the area of the
  union of the drawn surfaces, which ADR-0049 rejected.

Answer: (lead, 2026-12-14) A. The lead misread the test's hotspot when writing ADR-0049; its
Consequences are corrected. Renumbered from Q-0078, which main already uses.

## Q-0080 (2026-12-14) T-1139: one file outside the brief (implementer)

The brief lets `compositor_state.rs` and `output_removal.rs` change, but the `WindowList` is a
private field of `WindowRegistry`, so neither can call `follow_output_return` or
`forget_return_place` on its own. In
`crates/compositor/src/window_registry/output_changes.rs` the implementer turned the removal's
forwarding method into `follow`, which serves removal and return, and added
`forget_return_place` (also called by `maximize`).

- A (recommended): accept the file as part of the brief.
- B: name another place for these methods.

Answer: (lead, 2026-12-14) A. The brief now allows `crates/compositor/src/window_registry/`
and the shared test helper in `crates/window_management/tests/`.

## Q-0081 (2026-12-14) T-1139: fitting a returned frame against the old place (test author)

The brief's public interface says a returned floating frame is "fitted inside" the returning
output. The lead's round 1 test (outputs 1280x1080 and 1024x768, a 400x200 window at
(1400, 700)) expects the window back at (1400, 700), where it hangs below the second output.
The present `fitted` call would return it to (1400, 568), so recording the return place alone
does not make the test pass.

- A (recommended): fit only when the returning output's size differs from the removed one's, so
  the same monitor gives the exact old place and a changed one still keeps the window inside.
- B: fit only a frame that would not overlap the returning output at all.
- C: keep fitting always and change the test's expected place to (1400, 568).

The test is written for the lead's expectation, which A and B both meet.

Answer: (Human answer) A.

## Q-0081 (2026-12-14) T-1040: the brief's file list omits `xdg_shell_handler.rs` (test author)

For the lead. The window's frame size comes from `committed_size` in
`crates/compositor/src/xdg_shell_handler.rs`, which reads `buffer_size()`. The brief lists only
`window_layer.rs` for that change. With the frame left at the buffer size, the shadow is drawn
around the buffer instead of the viewport destination, so
`viewport_destination_decides_whether_a_window_casts_a_shadow` and the window size in
`viewport_scales_buffer_to_destination_size` cannot pass, and a title bar would be as wide as
the buffer.

- A (recommended): add `xdg_shell_handler.rs` to the brief's files and read `surface_size()`
  there too. `tasks.json` already allows all of `crates/compositor/src/`.
- B: keep the frame at the buffer size and weaken the two tests through a decision record.

Answer: (lead, 2026-12-14) A; the brief lists `xdg_shell_handler.rs` and `window_registry.rs`.
Renumbered from Q-0080, which T-1139 uses.

Done (implementer, 2026-12-14): A, as `tasks.json` allows it: one line in `xdg_shell_handler.rs`
now reads `surface_size()`. The lead still has to accept the file outside the brief's list.

## Q-0084 (2026-12-15) T-1031: the title bar's top resize strip against the corner test (implementer)

The brief puts the resize band on the title bar's top 4 pixels. `tests/window_corners.rs`,
`title_bar_painter_and_corner_mask_agree_on_transparent_pixels`, presses every pixel of the two
5 by 5 top corner squares and requires each painted one to drag the window. A strip over the full
width makes it fail.

- A (recommended, done): the strip runs between the rounded corners only. The corner squares
  behave as before; the diagonal corners are resized from the 8 pixels outside the frame.
- B: keep the strip at full width and change that test through a decision record.

Answer: A (lead, 2026-12-15). The rounded corners keep moving the window; their diagonal resize
is the 8-pixel band outside the frame.
## Q-0083 (2026-12-15) T-1029: apps are not told that maximize works (implementer)

For the lead. `wm_capabilities` still lists nothing (`compositor_state.rs`), although maximize
now works. Toolkits that read it, GTK 4 among them, may hide or ignore their own maximize button
and shortcut, which the brief's manual check uses (GNOME Text Editor). I did not test a real app.
`compositor_state.rs` is not in the brief's files, and
`tests/xdg_toplevels.rs::initial_configure_advertises_no_unimplemented_capabilities` asserts the
empty list.

- A (recommended): a follow-up, or this task through a decision record, lets the test author
  expect `maximize` in that test, and the implementer adds `WmCapabilities::Maximize` to
  `XdgShellState::new_with_capabilities`.
- B: keep the empty list until minimize and fullscreen exist, and drop the app's own maximize
  from the manual check.

Answer: A (lead, 2026-12-15). ADR-0050: the test author rewrites the capability test to expect
exactly `maximize`; the implementer advertises it in `compositor_state.rs`.

## Q-0085 (2026-12-15) T-1033: `fullscreen_and_maximized_windows_have_no_shadow` cannot pass as written (implementer)

`window_shadows.rs::fullscreen_and_maximized_windows_have_no_shadow` (acceptance test 5) asks the
window to cover the output, commits a 200x120 buffer and then reads the pixels 2 px below and
right of `desktop.frame(TITLE)`, expecting them to equal the output's far corner. A covering
window's frame is the whole 1920x1080 output, so both points lie outside the capture, `pixel_at`
returns `None` and the comparison with `Some(background)` fails for the maximized and the
fullscreen case alike (left `[Some((true, false)), Some((true, false))]`). The implementation does
remove the shadow: with a temporary probe beside the 200x120 buffer instead of the frame, the
fullscreen case read `(true, true)`. The maximized case needs a probe below its title bar.

- A (recommended): the test author probes the pixels beside the committed buffer (frame origin
  plus the title bar height, `WINDOW_WIDTH` by `WINDOW_HEIGHT`) instead of the frame, through a
  decision record, since acceptance tests change only that way.
- B: replace the check with one that the whole frame shows no shadow colour.

Everything else in T-1033 passes; this test stays red until the test changes.

Answer: (lead, 2026-12-15) A, through ADR-0052: the test probes beside the committed buffer,
inside the output. The test author changes it in round 2.

## 2026-12-15: T-1033 test 12 reads the pixel under the drawn pointer (implementer)

`a_click_on_the_fullscreen_fill_reaches_no_window_beneath` moves the pointer to a point on the
black fill, clicks and expects the captured pixel there to be opaque black. The capture includes
the pointer image, so the result depends on the cursor theme of the machine. On this machine
(system `default` theme) it fails with `[true, false, true], []`: the hidden window gets no
event, only the pixel differs. It passes unchanged with `env XCURSOR_PATH=/nonexistent` (built-in
arrow, black at its hotspot), and with cursor drawing switched off in `render_list.rs` for one
experiment. It will fail in `scripts/check` here once its ignore attribute is removed.

- A (recommended): the test author moves the pointer away from the clicked point (for example
  onto the fullscreen buffer) before the second capture. The check keeps its meaning: a raised
  window beneath would still show at that point.
- B: the test runs the compositor with a fixture cursor theme that is black or transparent at
  the hotspot, as the cursor tests do.

The implementer cannot edit tests. No production change is proposed: a visible pointer over the
fill is correct.


## 2026-12-15: T-1033 test 13 cannot see drawing on the neighbouring output (test_author)

Acceptance test 13 asks that an oversized fullscreen buffer is drawn and takes input only inside
its output. A headless capture holds only the output at (0, 0), and the old buffer spills only
right and down from its output, so no capture can show the neighbour. The test checks the input
half (clicks on the neighbour) and that the buffer is still drawn on its own output.

- A (recommended): the reviewer checks by reading the code that rendering is clipped to the
  output, and the test stays as it is.
- B: a new task adds a capture of a chosen output to `openlde_compositor`, and test 13 then
  reads the neighbour. This changes the public interface, which the brief rules out for T-1033.

## 2026-12-16: T-1033 test 13 sees the neighbour only on the left (test_author)

A headless capture holds only the output at (0, 0). Test 13 now captures a 125% neighbour on the
left and checks a subsurface reaching across the boundary. An oversized buffer itself spills
only right and down, so drawing into a right-hand neighbour is still not captured; there the test
checks input only. This updates the 2026-12-15 test 13 question.

- A (recommended): accept the left-hand capture, which fails when the fullscreen clip is
  removed, and let the reviewer check that the same clip covers the other edges.
- B: a new task adds a capture of a chosen output to `openlde_compositor` (public interface
  change, ruled out for T-1033).

## Q-0086 (2026-12-16) T-1055: copying a captured frame into a client buffer needs `unsafe` (lead)

ext-image-copy-capture hands the compositor a client shm buffer to fill. The pinned Smithay
(57e6972) has the protocol, but writes into an shm buffer only through
`with_buffer_contents_mut`, which gives a raw `*mut u8`. The workspace sets
`unsafe_code = "forbid"` (ADR-0003), which `#[expect]` cannot lift.

- A (recommended): one decision record allows `unsafe` in a single small module of the
  compositor (a bounds-checked copy into the mapped shm pool), with the lint changed from forbid
  to deny and an `#[expect(unsafe_code, reason = ...)]` on that module only.
- B: contribute a safe slice-based writer to Smithay and wait for it upstream; T-1055 stays
  blocked until then.
- C: capture only into dmabuf buffers rendered by the GPU, no shm; many capture clients
  (screenshots, OBS on some setups) then fail.

Answer: (Human answer) A.

## Q-0087 (2026-12-17) T-1145: exact-colour edge test against pixman's edge blending (lead)

T-1145 acceptance test 1 expects the last physical column and row of a fullscreen window at
scales 2.25 and 1.25 to be exactly the window colour. The fix now covers every pixel (no
resampling at 1:1 scales, a sub-pixel stretch 1920/1919 at 2.25), but the headless pixman
renderer used by the tests blends the outermost pixels of any upscaled buffer toward black
(at 2.25: 48,32,16 instead of 90,60,30; at 1.25: 75–83 instead of 90). GLES, used on DRM and in
nested mode, samples edges with clamp-to-edge and does not blend. Before the fix the column at
2.25 was pure black (uncovered).

- A (recommended): ADR-0053 changes test 1 to assert that no sampled edge pixel is the black
  backdrop or background (uncovered), instead of exactly the window colour. It still fails on
  the old code at 2.25.
- B: keep the exact expectation and make the test client render at native size through
  wp_viewporter, so pixman does not upscale; more test code, and it no longer covers
  integer-scale clients.
- C: keep the test as written and leave T-1145 unmerged until the renderer is changed.

Answer: (Human answer) A.

## 2026-12-21 T-1047 acceptance test cannot fail before the implementation

The brief's only acceptance test, `syncobj_global_is_advertised_when_the_device_supports_it`,
checks that a headless compositor does not advertise `wp_linux_drm_syncobj_manager_v1` and that
a committing client still gets frame callbacks. That is how headless behaves today, so the test
passes with `-- --ignored` before any implementation exists. No stub can make it fail without a
contrived assertion.

- A (recommended): keep the test as written, ignored with T-1047. It guards the headless
  regression once the implementer adds the DRM-only state; the DRM half stays with the reviewer
  and the manual check, as the brief says.
- B: add a second acceptance test in a later brief revision that needs a seam, for example a
  public `Compositor` option that injects a fake syncobj-capable device.

Answer: (Human answer) A.

## 2026-12-21 T-1048 headless compositor refuses every dmabuf import

The brief's test needs a client that commits a linear dmabuf buffer to a toplevel on a headless
compositor. `crates/compositor/src/compositor.rs` answers every import with
`state.answer_dmabuf_imports(|_| false)`, so the client always receives `failed` and never has a
buffer; `dmabuf.rs` only tests rejections, so this was not visible before. The test therefore
asserts `buffer_created == true` first, and the implementer must make headless imports succeed
(import through the `PixmanRenderer` that already supplies the advertised formats) before the
candidate query can name any window.

- A (recommended): the implementer changes the headless import closure to import into a
  `PixmanRenderer`, as the brief's "Files that may change" already covers `compositor.rs` loosely;
  the brief gets one added line. Existing rejection tests in `dmabuf.rs` use invalid parameters
  and stay valid.
- B: the brief is revised so the test uses a shared-memory buffer and the candidate rule ignores
  the storage kind in headless mode; this tests less of what the manual check needs.

Answer: lead (2026-12-21): superseded by the next question; pixman cannot import the test's memory file, so the headless loop answers `created` after Smithay's parameter check.

## 2026-12-21 T-1048 headless dmabuf imports are answered without a renderer

The question above recommended importing through a `PixmanRenderer`. `PixmanRenderer::import_dmabuf` fails with `Sync(Io(ENOTTY))` on the test client's buffer, a tempfile standing in for a dmabuf. The headless loop therefore answers every import `created` once Smithay's parameter check passed (`answer_dmabuf_imports(|_| true)`); `dmabuf.rs` still passes. Recorded on the crate page. Decision wanted only if a headless test must draw such a buffer.

Answer: lead (2026-12-21): keep `answer_dmabuf_imports(|_| true)` in headless. The crate page states what a headless draw does with a real dmabuf: pixman maps a linear buffer at draw time; one it cannot import is skipped for that frame. Remembering failed imports is filed as a follow-up task, not part of T-1048.

## 2026-12-21 T-1163 the acceptance test cannot fail before the implementation

The brief's one acceptance test (`dmabuf_window_is_shown_after_its_buffer_is_readable`) guards that the readiness blocker clears. A dmabuf commit without a blocker also maps the window and delivers the frame callback, so the test passes today; run with `--ignored` it reports `1 passed`. A red test would need an observable such as a count of pending dmabuf blockers, which is a new `pub` item and the brief says no public item changes.

Options:
- A (recommended): keep the test as written, ignored under the task id as the pipeline requires. The implementer's gate is `scripts/check` plus the reviewer reading that `generate_blocker(Interest::READ)` is inserted on every backend.
- B: the lead amends the brief with a `pub` test-visible counter of pending readiness blockers and adds a second acceptance test that asserts it is zero after a readable commit and positive while a commit is held.

Answer: lead (2026-12-21): A, as the human answered the same question for T-1047.

## 2026-12-22 T-1059 the background colour: token dependency, README guard and what the session draws

Four things the brief assumes that the repository does not give the implementer.

1. `frame_uniform_colour = "background"` means the light theme's background token from `openlde_theme`, but `tools/code_style_check/allowed_dependencies.toml` lets `openlde_end_to_end_testing` depend only on `openlde_configuration`, and the file is protected. The comparison therefore repeats `#eef1f5` (`LIGHT_BACKGROUND` in `title_bar_tokens.rs`, a title bar token) in `expectation_check.rs`.
2. `crates/session/src/main.rs` builds the `Compositor` without `background_colour`, so a real `openlde` session on DRM clears the output to the default `[0, 0, 0, 255]`. No code draws a light background yet, so `boot_to_background` can only pass once the session paints the token; neither `crates/session` nor `crates/compositor` is among the files this brief allows.
3. The capture in the VM is 2560x1080, not the 1280x800 the scenario expects: `modes_in_order` ranks connector modes by area, so the compositor takes the largest mode virtio-gpu offers, not the `xres`/`yres` one QEMU announces as preferred. `boot_to_background` therefore fails `frame_size` as well as `frame_uniform_colour` (actual `#000000`); every other step passes (`launch`, `capture`, `signal`, `process_exit_code`, `console_active`).
4. `tests/scenarios/README.md` is in the brief's file list, but the guard hook refuses implementer edits under `tests/`; the README keeps its old text.

Options:
- A (recommended): a follow-up task makes the compositor prefer the connector's preferred mode (or the VM offers one mode); the human allows `openlde_theme` for `openlde_end_to_end_testing` in `allowed_dependencies.toml`; a follow-up task makes the session pass the light background token to `Compositor` and the runner reads the token instead of repeating it; the lead applies the README text from the crate page.
- B: the brief is amended so this task may also set the session background and the token constant lives in a shared place both crates may use.

Answer: (lead, 2026-12-22) Scope widened, no new task. (1) The comparison keeps `#eef1f5` for now; the dependency of `openlde_end_to_end_testing` on `openlde_theme` is a rule change for the human (filed separately). (2) This task may edit `crates/session/src/main.rs` (or a new helper file in `crates/session/src/`) so the session passes `TitleBarTokens::for_scheme(ColourScheme::Light).background()` as `background_colour`. (3) ADR-0043 stands: the compositor keeps the largest mode. The runner configures QEMU so the largest mode the guest lists equals the scenario's declared `output`; if QEMU cannot list 1280x800 as the largest, the test author changes the declared size and `frame_size` in both scenario files to a size QEMU can make the largest, citing ADR-0043. (4) The test author applies the README text.

## 2026-12-22 Q-0090 May the scenario runner read colours from the theme crate?

For the human. `tools/code_style_check/allowed_dependencies.toml` (protected) lets
`openlde_end_to_end_testing` depend only on `openlde_configuration`. T-1059's check of
`frame_uniform_colour = "background"` therefore repeats the light background `#eef1f5` instead of
reading the `openlde_theme` token, and must be kept in step by hand.

- A (recommended): add `openlde_theme` to `openlde_end_to_end_testing`'s allowed dependencies; a
  follow-up task (T-1170) then reads the token.
- B: keep the copy; a test in `openlde_theme` pins the value so a change shows up.

Answer: (Human answer) A.

## 2026-12-22 T-1171 two acceptance tests contradict the brief's own numbers

Both tests are the test author's; the implementer may not edit them.

1. `scenario_file.rs::swipe_after_a_held_swipe_is_rejected_with_its_line` expects line 19. In the
   scenario text the test builds, the second swipe's `action` is on line 18 (the file starts on line 1
   with `name`; the same counting passes `unknown_step_is_rejected_with_its_line`). `SwipeWhileFingersHeld`
   carries 18, which is what the brief says ("the line of the second swipe's `action` value").
2. `virtual_input_script.rs::swipe_past_the_touchpad_edge_is_refused` expects `delta_y = 1200.0` to fail.
   1200 normalised units are 30.48 mm; the fingers start at the vertical centre (35 mm of 70), so they end
   at 65.5 mm, inside the declared 0..=2800. The brief's rule (start and end inside the declared ranges)
   accepts it. The `delta_x` cases pass.

Options:
- A (recommended): the test author corrects the line constant to 18 and uses `delta_y = 1800.0`
  (45.7 mm, ends at 81 mm) for the downward case.
- B: the brief adds an edge margin (at least 5 mm, below 22 mm) to the swipe rule; the rule then is not
  "the declared range" any more.

Answer: (lead, 2026-12-22) A, done by the lead: the line constant is 18 and the downward case uses `delta_y = 1500.0` (38.1 mm, ends at 73 mm); the brief's 1200 was the lead's arithmetic error. No margin.

## 2026-12-22 T-1178: type_in_terminal types before foot can take the keys

`type_in_terminal` fails on every unloaded VM run (two of two, 27.6 s each): `expect output_file:typed_word.txt` observes `""` for the whole 15000 ms, so the file exists but is empty. The guest log shows the wait loop works; the cause is the scenario: `process_running:foot` becomes true as soon as the process exists, so `type_text` starts before the window has keyboard focus and the first characters are lost (`cho uinput > file` creates an empty file). The old `wait 3000` covered this by accident.

Options:
- A (recommended): the test author puts a state that means "window drawn and focused" between the `foot` expectation and `type_text`, for example `frame_uniform_colour = "mixed"` with `within_milliseconds = 15000` (open_terminal does the same), or keeps a short `wait` after it.
- B: add an `expect` property for the focused window to the guest; larger, needs a brief.

Answer: (lead, 2026-12-23) A: before `type_text`, expect `frame_uniform_colour = "mixed"` with `within_milliseconds = 15000` (foot's window is drawn, so it is mapped and focused); keep the `process_running:foot` expectation before it.

## 2026-12-23 T-1066: stack_pin test hardcodes the Smithay revision the task moves

`crates/compositor/tests/stack_pin.rs` asserts that Cargo.lock names Smithay at exactly `57e69728...` (constant `PINNED_SOURCE`). Moving the pin to master `907cdaa7` (the point of T-1066) makes `smithay_comes_from_the_pinned_revision` fail, so `scripts/check` stops at the `tests` stage. The brief does not list the test among the files that may change and implementers may not edit tests. Everything before it is green with the new pin: format, style, clippy (29 s), and the whole workspace builds with Smithay 907cdaa7 and winit 0.31.0-beta.5 without any source change.

Options:
- A (recommended): the lead (or test author, through a decision record) updates `PINNED_SOURCE` to the new revision; the implementer then redoes the step from the patch in `target/handoff/T-1066-step1-smithay.patch` (Cargo.toml rev, Cargo.lock) and continues with `cargo update`, the toolchain and `scripts/nightly`.
- B: change the test to read the expected revision from Cargo.toml, so later upgrade tasks need no test edit (also needs a decision record).

Answer: (lead, 2026-12-23) A, done by the lead: ADR-0004 says each milestone's upgrade task moves the revision, so `PINNED_SOURCE` now names `907cdaa774f9d7d62a2767a4de98bd4c6780df12` and the Smithay step from the handoff patch is re-applied (Cargo.toml, Cargo.lock). The implementer continues with `cargo update`, the toolchain and `scripts/nightly`.

## 2026-12-23 T-1066: the toolchain move needs two protected paths

The brief lists `rust-toolchain.toml` (channel 1.98.0 → 1.100.1), but the file is in `.agents/protected_paths` and the guard blocks the implementer. On 1.100.1 (`cargo +1.100.1 clippy ... -D warnings`) three `clippy::map_unwrap_or` errors fail in `tools/code_style_check/src/macro_expressions.rs:6`, `public_interface_rule.rs:52` and `public_type_rule.rs:42` (protected too; clippy suggests `.map_or_default(...)`). Cargo 1.100 also warns `unused_dependencies` in five crate manifests and for two workspace dependencies (named in the journal). Smithay and `cargo update` are done and green; nightly passes all four scenarios on them.

Options:
- A (recommended): the lead changes `channel` to `1.100.1` and fixes the three lines in `tools/code_style_check` with `map_or_default`, with the human's approval for the rule tool; the implementer then runs `scripts/check`, removes the unused dependencies from the crate manifests (add them to the brief), runs a second `cargo update`, writes the ADR-0006 "Pin moved" line and reruns `scripts/nightly`.
- B: keep 1.98.0 for M1 and move the toolchain in the next milestone's upgrade task; then the brief's acceptance test 3 drops the Rust line.

Answer: (lead, 2026-12-23) B for M1: Rust stays at 1.98.0; the move needs protected paths (`rust-toolchain.toml`, `tools/code_style_check/`), which need the human's approval, and the lead does not wait. The lead asks the human (Q-0091) and the next milestone's upgrade task moves the toolchain with the three `map_or_default` lines and the unused-dependency cleanup.

## 2026-12-23 Q-0091 May the M2 upgrade move Rust to 1.100.1 and fix three lines in the style tool?

For the human. T-1066 moved Smithay to master `907cdaa7` and every crate inside its semver
range (all green, nightly passes), but Rust stays at 1.98.0: `rust-toolchain.toml` and
`tools/code_style_check/` are protected, and Rust 1.100.1's clippy rejects three
`map(...).unwrap_or(...)` lines in the style tool (`macro_expressions.rs:6`,
`public_interface_rule.rs:52`, `public_type_rule.rs:42`; clippy suggests `map_or_default`).

- A (recommended): allow the M2 upgrade task (T-2044) to set `channel = "1.100.1"` (or the newest
  stable then) and rewrite those three lines with `map_or_default`; no rule changes, only the
  same checks written the way the new clippy accepts.
- B: keep 1.98.0 until you decide otherwise.

Answer: (Human response) A.

## 2026-12-23 Q-0092 Absolute performance budgets for frame time and memory

For the human, before the M1 gate. The plan sets one number, "first frame under 300 ms after
login"; for frame time per scenario and memory after startup it names the measures but no
numbers, so today only a regression of more than 10 % can fail. M1 measured
(docs/testing/performance/M1.md): first frame median 598 ms in the VM, 312 ms nested on the
laptop; resident memory 119 to 131 MiB, peak 132 to 177 MiB. Frame time is not measurable as a
budget until T-1180.

- A (recommended): memory after startup at most 200 MiB resident until M8, then tightened from
  M7's numbers; frame time decided after T-1180 measures render time (the lead proposes a number
  then); first frame stays 300 ms (T-8005).
- B: give your own numbers now.
- C: only regressions fail until M8.

Answer:  (Human response) A.

## 2026-12-23 Q-0093 M1 gate: do you approve milestone M1?

For the human (T-1070). M1 is complete on main at `fc89d2c5`: every M1 task is done except the
gate itself and T-1030 (minimize, blocked by Q-0082 B and moved to M2). Please:

1. Run `docs/testing/manual/M1-checklist.md` on the laptop (30 to 40 minutes) and mark each line
   pass or fail with a note; every failed line becomes a task.
2. Look at `docs/testing/demos/M1.webm`, `docs/roadmap/reviews/M1-architecture.md` and
   `docs/testing/performance/M1.md` (first frame 598 ms in the VM and 312 ms nested, over the
   300 ms budget; T-1179 measures where the time goes).
3. Answer Q-0091 (Rust toolchain in M2) and Q-0092 (performance budgets).

- A (recommended once the checklist passes): approve M1; the lead records the approval, files
  the failed lines as tasks and continues with M2.
- B: not yet; name what must change first.

Answer: (Human response) A.

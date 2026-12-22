# Crate `session` (`openlde_session`)

The `openlde` binary. Starts the process, builds the calloop event loop, the services runtime and every subsystem, wires their channels together and supervises them.

## Responsibilities

- Parse the command line and the configuration, choose the backend (DRM/KMS on a TTY, nested inside a running session, headless on request).
- Own the two thread groups: the compositor thread (calloop) and the services runtime (tokio), connected by calloop channels.
- Translate between `system_services` events and `shell_interface` view models, so neither crate depends on the other.
- Install the panic hook that writes a crash report; after two crashes within a minute restart in safe mode without the shell UI.

## Nested mode

`openlde --nested [--socket <name>]` runs the compositor's nested backend on the main thread. The socket is `$XDG_RUNTIME_DIR/<name>`, by default `openlde-<process id>`; without `XDG_RUNTIME_DIR` it fails. Once the window is open and the socket bound it prints `WAYLAND_DISPLAY=<name>` on stdout and serves clients until SIGTERM, until the host window closes or until the connection to the host is lost, then exits with 0. A failure is logged and exits with 1. `--help` and `--version` are answered first.

## Backend choice

`ResolvedBackend::choose(choice, &DisplayEnvironment)` turns the command line's `BackendChoice` into `Drm`, `Nested` or `Headless`. An explicit `--drm`, `--nested` or `--headless` always wins. `Automatic` is `Nested` when `WAYLAND_DISPLAY` or `DISPLAY` is set (a running desktop) and `Drm` when neither is (a text console). `DisplayEnvironment::from_process` reads both variables and treats an empty value as unset; tests build one with the builder. `main` logs the chosen backend at info level as `starting the <DRM|nested|headless> backend`.

The DRM backend (`Compositor::start_drm`) behaves like the nested one: same socket, same `WAYLAND_DISPLAY=<name>` line, same exit on SIGTERM with 0. It must run on a seat libseat can open (logind or seatd). `--headless` starts `Compositor::start_headless`, which renders offscreen on its own thread; it prints the same line, serves clients, and on SIGTERM stops the compositor thread and exits with 0. All three backends go through `RunningCompositor::run_until(termination)`; for headless it also returns when the compositor thread ends on its own, which logs `failure while running the headless compositor: <error>` with the thread's error and exits with 1 instead of keeping a dead socket until SIGTERM. Failures read `cannot start the <DRM|nested|headless> compositor: <error>` and `failure while running the <DRM|nested|headless> compositor: <error>`.

SIGTERM arrives through calloop's `Signals` source, which blocks the signal and reads it from a signalfd. `main` therefore creates it before anything starts a thread, so every thread inherits the mask. Two consequences: a SIGTERM during startup waits until the loop runs, so a start that hangs on an unresponsive host needs SIGKILL; and child processes would inherit the blocked signal, so whatever launches applications must restore the mask in the child (see Terminal). SIGINT keeps its default action.

Time from SIGTERM to the end of `main` for `openlde --nested` with a software renderer (`LIBGL_ALWAYS_SOFTWARE=1`), measured in T-1073 over 85 runs of `nested_session_serves_a_client_and_exits_cleanly_on_sigterm`: the loop ends 0.02 to 0.5 ms after the signal is read, dropping the backend (window, EGL and llvmpipe) takes 5 to 73 ms, and dropping the two logging writers about 0.1 ms, at most 87 ms in all, whether 14 busy processes or 4 processes writing and syncing files ran beside it. No run missed the test's 2 s budget. The test's socket and state directory were then in a `tempdir()` under `/tmp`, a tmpfs here, so the filesystem journal wait described on the compositor page did not apply to them. Since T-1094 the process tests in `nested_startup.rs`, `nested_session.rs` and `backend_choice.rs` make that directory with `tests/runtime_directory_support`'s `temporary_runtime_directory`, a `TempDir` under `XDG_RUNTIME_DIR` (the system temporary directory when it is unset), as ADR-0026 says, because `/tmp` is nearly full.

T-1093 measured the same test while a parallel `scripts/check` built from a clean target directory (load average 15 to 40, I/O pressure "full" 30 to 80 %), with the same probes plus a `/proc` sampler of every thread's state: 9 failures in 1259 runs. One missed the 2 s exit: SIGTERM was read and `main` ended 20 ms later, but the process lingered more than 2 s after that and did not exit for about 16 s more, even after SIGKILL. The other eight failed at startup: the client got no answer within 5 s, or the host saw no mapped window. In every stall the sampler caught, a thread was in uninterruptible sleep on the ext4 build disk, and almost always in Mesa's shader cache. The main thread read `~/.cache/mesa_shader_cache_db/part0/mesa_cache.idx` and waited for the filesystem journal (`do_get_write_access`) for up to 9 s, because a cache hit rewrites the index. The other nested process meanwhile waited for the cache's file lock (`locks_lock_inode_wait`). Mesa also writes the cache from its `disk$0` thread and finishes those writes when the process exits, which fits the exit stall. Smaller stalls were page faults on the binary and reads of the cursor theme under `/usr/share/icons`. The socket in `/tmp` never showed up. SIGTERM itself was always read within 43 ms, and the loop and teardown stayed under 0.4 s. In 483 runs alternated with those, `MESA_SHADER_CACHE_DISABLE=true` was set in the test's environment (the child inherits it) and nothing failed. The session cannot set that variable for itself: `set_var` is `unsafe` in edition 2024 and the workspace forbids `unsafe`. Every test that spawns `openlde --nested` therefore sets `MESA_SHADER_CACHE_DISABLE=true` on the child (Q-0035 A, ADR-0026 amendment); a real session keeps its cache.

T-1094 measured `openlde --headless` the same way, with the runtime and state directories under `XDG_RUNTIME_DIR` (a tmpfs). Probes marked when SIGTERM was read, when the waiting loop returned, when the compositor thread's loop returned and was joined, and when the logging writers were dropped at the end of `main`; a `/proc` sampler recorded the child's threads in uninterruptible sleep. Beside three `scripts/check` rounds built from an empty target directory (load average median 16, at most 48), 2133 runs of `headless_when_requested` did not fail once. From reading SIGTERM to the end of `main` took 2.6 ms in the median, 25 ms at the 99th percentile and 90 ms at most; most of it is the compositor thread leaving its loop and disconnecting clients (median 1.9 ms). The process was gone at most 140 ms after SIGTERM. The stalls the sampler caught were all during startup: page faults on the 277 MB debug binary waiting for the encrypted root disk (`__map_bio`, `mempool_alloc`) and a `statx` on ext4 by the compositor thread. They made single runs last up to 16.5 s, still inside the test's 20 s startup budget. The shutdown path is a few milliseconds of in-process work and nothing in it waits on a disk, so no code changed. The 2 s miss seen in the T-1093 review was not reproduced.

## Session environment

`SessionEnvironment::builder().wayland_display(name).backend(backend).build()` describes what
every program the session starts must see: `WAYLAND_DISPLAY=<name>`, `XDG_CURRENT_DESKTOP=openLDE`
(the name portals will match `openlde-portals.conf` against in M6), `XDG_SESSION_TYPE=wayland` and
`XDG_SESSION_DESKTOP=openlde`. `backend` defaults to `Nested`. `variables` lists the four pairs.
The workspace forbids `unsafe`, so the session cannot `set_var` its own environment; instead
`command(program)` returns a `Command` with the four variables added to the inherited ones, and
every launcher starts children through it. The session's own environment stays unchanged.

`publication` is the command that hands the variables to the systemd user manager and the D-Bus
activation environment: `dbus-update-activation-environment --systemd WAYLAND_DISPLAY
XDG_CURRENT_DESKTOP XDG_SESSION_TYPE XDG_SESSION_DESKTOP`, itself carrying the values. It is
`None` for the nested and headless backends, so a nested session leaves the host's session alone.
`withdrawal` is the matching command: `systemctl --user unset-environment WAYLAND_DISPLAY
XDG_CURRENT_DESKTOP XDG_SESSION_TYPE XDG_SESSION_DESKTOP`, `None` for nested and headless.
The D-Bus activation environment has no unset call; the systemd side is what D-Bus services
started through systemd read, so that is the one withdrawn.

`publish` starts a `PublishedEnvironment` guard with these two commands and returns it, or `None`
when there is nothing to publish or the thread cannot start (logged as a warning). `start` runs
the publication on the `openlde-environment` thread, where a command still running after five
seconds is killed. A command that cannot start or exits unsuccessfully is logged as a warning
with its program name; success is logged at info level. `main` builds the environment once the
socket is bound and the `WAYLAND_DISPLAY=<name>` line is printed and calls `publish`; the
compositor starts without waiting for the thread, so a slow D-Bus never delays it.

Dropping the guard withdraws, and `main` keeps it alive while `run_until` runs, so the
variables are withdrawn when the loop ends normally, with an error or by a panic: `Drop` runs
during unwinding because the release profile keeps `panic = "unwind"`. An abort or a signal
that kills the process leaves them published. The drop has one second in all. It polls the
publisher thread until it has finished, so the withdrawal does not overtake the publication,
but for at most 600 ms. It then runs the withdrawal and kills it after what is left of the
second, and never after less than 200 ms (Q-0046), so a hung publisher leaves the withdrawal
about 400 ms (Q-0049). It never joins a running thread, so a hung user manager delays the exit
by about that second. A publisher still running after 600 ms is logged and left alone. The
withdrawal then runs beside it, so a publication that reaches the user manager later still
leaves the variables published. A guard that was built but not started
does nothing when dropped.

## Terminal

`main` builds the compositor with `open_terminal` set by `terminal_launcher` (`terminal_launcher.rs`, private to the binary). The program is chosen once, at startup before the compositor serves anything, with `openlde_input::TerminalChoice` from `$TERMINAL` and `$PATH`, because the lookup runs `stat` over the search path. `$TERMINAL` is passed on as an `OsString`, so whatever bytes it holds it is checked the same way: a value that names no installed program, UTF-8 or not, falls back to a terminal on `$PATH` (T-1110). With no terminal installed a warning is logged and the compositor gets no launcher.

`main` also passes `background_colour` (`background_colour.rs`, private to the binary): the `DesktopTokens` background of `ColourScheme::DEFAULT` (dark, ADR-0029) from `openlde_theme` as four channels, so a real session clears its output to the desktop background instead of the compositor default black, the same scheme the title bars use (T-1059, T-1170; the `boot_to_background` scenario checks it).

On Super+Return the closure only starts the `openlde-terminal` thread. That thread runs `env --default-signal=TERM <program>` from `SessionEnvironment::command`, with standard input closed, and waits for it, so the compositor thread never waits and no zombie is left. `env` (GNU coreutils) unblocks SIGTERM and then executes the terminal in the same process; without it the terminal and everything started in it would inherit the blocked signal, and the workspace's ban on `unsafe` rules out restoring the mask in a `pre_exec` hook. Failures to start are logged as warnings. Quitting the session does not kill terminals; they lose their compositor.

In nested mode the terminal inherits the host's environment plus the session variables, including `DISPLAY`, so an X11-only terminal (`xterm`) opens on the host, and a terminal served by an already running process (`gnome-terminal`) may too.

The host compositor sees Super first and may keep a chord for itself. What KDE does has not been observed: it needs a person at a KDE session (the T-1099 manual check). Plasma's default global shortcuts bind Meta+Q to the activity switcher, as far as the implementer knows, so Super+Q is the chord to try first.

The session logger sends events to stderr and a file using background writers.
The file is named `session-<UTC time>.log`, where the time is seconds since the
UTC epoch with nine fractional digits; an existing file is reported as an error.
`OPENLDE_LOG` takes any level `tracing` parses, including `off` and numbers; unset,
empty or unknown text means `info`. Subscribers made by the same logger share the
writers. Keep the logger alive until the session finishes
so its worker guards can flush the final events.

## Records from the `log` crate

Dependencies that report through `log`, among them `wayland-backend` since T-1086, reach the
same writers through `LogBridge`. `main` installs it right after the tracing subscriber with
`repeats_per_window(5)` and `window(Duration::from_secs(1))`, because a lost host makes
`wayland-backend` repeat `Io error: Broken pipe` without end.
`host_loss_leaves_no_burst_of_broken_pipe_errors` allows seven such lines (ADR-0047, ADR-0051): five
from `wayland-backend`, one from `winit_wayland::event_loop`, which logs through `tracing` and so
passes the bridge by, and sometimes one flush error from `calloop-wayland-source`. That crate
writes it with `eprintln!` unless its `log` feature is on, so `Cargo.toml` names it with that
feature (T-1140) and the line comes through the bridge with a level;
`host_loss_errors_all_come_through_the_log` checks that no `Broken pipe` line lacks one. `install` makes the bridge the `log` crate's logger with the maximum level
`Trace`; a second call in one process returns a `LoggingError`.

A record the subscriber would not take, because of `OPENLDE_LOG`, is ignored before its message
is formatted. Every other record goes to `tracing` through `tracing_log::LogTracer`, unless a
record with the same level, target and formatted message was already forwarded
`repeats_per_window` times in the current window. A window starts with the first such record and
is not extended by later ones. When a window that dropped records has ended, the next record with
that key is preceded by one `warn` record, `<n> repeats of the previous <target> record were
dropped`. Nothing runs on a timer, so the count of a burst that never recurs is not reported, and
`OPENLDE_LOG=error` hides the summary.

The compositor thread logs through the bridge and never waits for anything, so the bridge only
tries its lock. While another thread holds it, the record is forwarded without being counted or
limited, so concurrent records can exceed the limit.

The table holds at most 256 keys. At most once per window the bridge forgets the keys whose
window has ended without a drop. A new key that finds the table full evicts the key whose window
started earliest, with its unreported count; if that record recurs, it is limited afresh. The
bound is on the number of keys, not on the length of their messages. The bridge does not hold
its lock while it forwards.

## Services runtime

`ServicesRuntime::start` builds a multi-thread tokio runtime (at least one worker, threads
named `openlde-services`) and returns `RunningServices` with the receiving end of a calloop
channel, which the caller inserts into its event loop (ADR-0003). Sending never blocks.

`supervise` runs one named task. The factory is called inside a spawned tokio task for every
start, so a panic in the factory or in its future ends at the `JoinHandle`, is logged through
`tracing` with the task's name, and the task starts again after a delay. A task that returns
is not restarted. The delay starts at `initial_backoff`, doubles up to `maximum_backoff` and
returns to `initial_backoff` after a run of at least `stable_run`, an optional builder field
that defaults to 60 seconds. `restart_count` counts a
restart when a worker starts the new attempt, before the factory is called: a retry cancelled
while queued is not counted. It is 0 for an unknown name. Tasks supervised under the same name
share one count.

A run lasts from the start of the attempt on the worker through the poll that panics, including
the time spent unwinding that poll. Dropping the future after the poll is outside that interval,
as is time spent waiting for a worker or for the supervisor. A panic in the factory is a run
of zero.

The supervisor drops the panic payload from the `JoinError` and any payload from its
destructor under separate `catch_unwind` calls. If the second destructor also panics,
the supervisor leaks that third payload and proceeds with the retry. This bounds cleanup
for payloads that keep panicking as they are dropped.

`shutdown` cancels every task at its next await point and blocks the calling thread for at
most `timeout` while the runtime threads stop. Call it off the compositor thread, or after the
event loop has ended, never from an event loop callback. Dropping `RunningServices` without it
cancels the tasks in the same way but never waits: a service stuck in a synchronous poll keeps
its thread until that poll returns or the process exits. A runtime that cannot start returns
`ServicesRuntimeError`, whose `source` is the I/O cause.

## Crash reports

`main` installs the `CrashReport` panic hook before it starts anything else, with
`<XDG state home>/openlde` as its state directory and `Logging::log_file_path` as the log to
quote. `install_panic_hook` starts the `openlde-crash-report` thread. The hook captures the
message, the location, the thread name, the time and, when available, an unresolved backtrace
in memory and queues them for that thread. It does not wait for the report, so a panic
that a boundary on the compositor thread catches costs that thread no file access by this
crate. Resolving the backtrace symbols, reading the log and writing the report happen on the
writer thread. A write error is ignored after one attempt, because the process is already
failing. If the thread cannot start, no hook is installed and a line on stderr says so.

Dropping the installed hook waits until every queued report is written. `main` runs the session
inside `catch_unwind`, then drops the hook with `drop(take_hook())` and resumes the unwinding,
so a report of a panic that unwinds out of `main` is written before the process exits. That
wait has no time limit and happens only when the session is over. `std::process::exit` and an
abort, for example a panic in a destructor that runs during unwinding, skip the wait, and
queued reports can be lost.

`std` uses the same lock for backtrace capture, symbol resolution and its default panic
diagnostics, including when `RUST_BACKTRACE` is unset. The writer takes the write side of an
`RwLock` while it resolves symbols. If the hook acquires the read side with `try_read`, it holds
it across backtrace capture and the call to the previous hook, which prevents the writer from
starting symbol resolution between them. If `try_read` fails, the hook queues the report
without a backtrace and skips the call to the previous hook. That report contains
`<not captured: an earlier backtrace was being resolved>`. Q-0024 records the backtrace tradeoff.

`write_for` captures, resolves and writes synchronously outside the installed hook's gate.
Call it off the compositor thread.

A report is `<state directory>/crashes/crash-<UTC time>.txt`, with the time of the panic written
as in the log file names; an existing file is never overwritten. It holds the panic message
(`<not text>` for a payload that is not a string), the location, the thread name, a backtrace
captured even when `RUST_BACKTRACE` is unset (or the note above when it was skipped), and the
last log lines.

The log lines are at most the last 100 lines within the final 64 KiB of the file given to the
builder's optional `log_file_path`. The log writers run in the background, so events emitted
just before the panic may be missing. The section is empty when no path was given or the file
cannot be read.

The hook runs for every panic, including one that is caught afterwards, such as a panic in a
supervised service. A report therefore does not by itself mean that the process ended.

## Developer install

`tools/install_developer_session` installs or removes a development build for manual testing from a login screen (`--dry-run`, `--remove`, `--prefix <directory>`, `--binary <file>`). The prefix defaults to `/usr/local` (where SDDM reads `share/wayland-sessions` and GDM finds it through `XDG_DATA_DIRS`). Without `--binary`, it builds `openlde_session` in `--release --locked` mode as the calling user and refuses to run as root. It installs `<prefix>/bin/openlde` (mode `755`) and `<prefix>/share/wayland-sessions/openlde.desktop` (mode `644`, rendered from `data/openlde.desktop` with `Exec=<prefix>/bin/openlde --drm` and `TryExec=<prefix>/bin/openlde`, because a display manager may leave `DISPLAY` set), replacing both files atomically by rename and invoking `sudo` only after announcing it when the prefix is not writable. With `sudo` each file is copied by `sudo install` to `.<name>.new` beside its target and renamed over it by `sudo mv`, so every command in the `sudo` log names the files it touches; the rendered entry is staged under the repository's `target/`. `--dry-run` prints the two target paths without building or writing, and `--remove` deletes only those two files.

## Performance probe

`PerformanceProbe` (T-1063) gathers the three numbers the human compares between builds: the time to the first presented frame, the frame-time percentiles and the memory the process holds. `PerformanceProbe::started_now()` (or `started_at(instant)`, which tests use) fixes the start; `frame_presented(now)` is called once per presented frame. The first call fixes `time_to_first_frame` (from the start to that frame). Every later call adds the interval since the previous frame to a bounded log of the last 8192 intervals, from which `frame_time_percentiles` returns the median, 95th and 99th percentile (nearest rank) and the longest interval as `FramePercentiles`; both answers are `None` until a frame, or two frames, have been seen.

`report` writes up to three info lines to the session log: `time to first frame` with `first_frame_milliseconds`, `frame times` with `median_milliseconds`, `ninety_fifth_milliseconds`, `ninety_ninth_milliseconds` and `longest_milliseconds`, and `memory use` with `resident_kibibytes` and `peak_kibibytes`, all milliseconds with two decimals. `MemoryUsage::of_process` reads `VmRSS` and `VmHWM` from `/proc/self/status` (`from_status` parses the text and is the part the tests feed). The file read means `report` runs off the compositor thread: `main` creates the probe when `run_compositor` starts and reports once after the compositor has stopped. The compositor's builder takes a frame observer (T-1146), and `run_compositor` gives it one: the probe lives in an `Arc<Mutex<PerformanceProbe>>`, the observer is a closure that `try_lock`s it and calls `frame_presented(Instant::now())` (a frame that finds the lock taken is skipped, so the compositor never waits and no lock is held across its dispatch), and `main` locks it once after the compositor has stopped to call `report`.

## Boundaries

- May depend on: `openlde_compositor`, `openlde_window_management`, `openlde_input`, `openlde_shell_interface`, `openlde_application_launch`, `openlde_system_services`, `openlde_theme`, `openlde_configuration`. The graph is enforced from `tools/code_style_check/allowed_dependencies.toml`. Its tests may also use `openlde_end_to_end_testing`, as a dev-dependency only.
- Built in: M1 (startup and backends), M8 (crash-loop guard, safe mode).

## Public interface

Generated by `cargo run -q -p code_style_check -- --print-interface session`; `scripts/check` fails when it no longer matches the code.

```public-interface
crash_report.rs: impl CrashReport: fn install_panic_hook(self)
crash_report.rs: impl CrashReport: fn write_for(&self, panic_hook_information: &PanicHookInfo<'_>,) -> Result<PathBuf, CrashReportError>
crash_report.rs: struct CrashReport
crash_report_error.rs: struct CrashReportError
display_environment.rs: impl DisplayEnvironment: fn from_process() -> Self
display_environment.rs: struct DisplayEnvironment
frame_percentiles.rs: impl FramePercentiles: fn longest(&self) -> Duration
frame_percentiles.rs: impl FramePercentiles: fn median(&self) -> Duration
frame_percentiles.rs: impl FramePercentiles: fn ninety_fifth(&self) -> Duration
frame_percentiles.rs: impl FramePercentiles: fn ninety_ninth(&self) -> Duration
frame_percentiles.rs: struct FramePercentiles
level_filter.rs: impl LevelFilter: fn from_environment(name: &str) -> Self
level_filter.rs: impl LevelFilter: fn from_text(text: &str) -> Self
level_filter.rs: struct LevelFilter
lib.rs: use crash_report::CrashReport
lib.rs: use crash_report_error::CrashReportError
lib.rs: use display_environment::DisplayEnvironment
lib.rs: use frame_percentiles::FramePercentiles
lib.rs: use level_filter::LevelFilter
lib.rs: use log_bridge::LogBridge
lib.rs: use logging::Logging
lib.rs: use logging_error::LoggingError
lib.rs: use logging_subscriber::LoggingSubscriber
lib.rs: use memory_usage::MemoryUsage
lib.rs: use performance_probe::PerformanceProbe
lib.rs: use published_environment::PublishedEnvironment
lib.rs: use resolved_backend::ResolvedBackend
lib.rs: use running_services::RunningServices
lib.rs: use services_runtime::ServicesRuntime
lib.rs: use services_runtime_error::ServicesRuntimeError
lib.rs: use session_environment::SessionEnvironment
log_bridge.rs: impl LogBridge: fn install(self) -> Result<(), LoggingError>
log_bridge.rs: struct LogBridge
logging.rs: impl Logging: fn log_file_path(&self) -> &Path
logging.rs: impl Logging: fn subscriber(&self) -> Result<LoggingSubscriber, LoggingError>
logging.rs: struct Logging
logging_error.rs: struct LoggingError
logging_subscriber.rs: type LoggingSubscriber = Box<dyn Subscriber + Send + Sync>
memory_usage.rs: impl MemoryUsage: fn from_status(status: &str) -> Option<MemoryUsage>
memory_usage.rs: impl MemoryUsage: fn of_process() -> Option<MemoryUsage>
memory_usage.rs: impl MemoryUsage: fn peak_kibibytes(&self) -> u64
memory_usage.rs: impl MemoryUsage: fn resident_kibibytes(&self) -> u64
memory_usage.rs: struct MemoryUsage
performance_probe.rs: impl PerformanceProbe: fn frame_presented(&mut self, now: Instant)
performance_probe.rs: impl PerformanceProbe: fn frame_time_percentiles(&self) -> Option<FramePercentiles>
performance_probe.rs: impl PerformanceProbe: fn report(&self)
performance_probe.rs: impl PerformanceProbe: fn started_at(started: Instant) -> PerformanceProbe
performance_probe.rs: impl PerformanceProbe: fn started_now() -> PerformanceProbe
performance_probe.rs: impl PerformanceProbe: fn time_to_first_frame(&self) -> Option<Duration>
performance_probe.rs: struct PerformanceProbe
published_environment.rs: impl PublishedEnvironment: fn start(mut self) -> Option<Self>
published_environment.rs: struct PublishedEnvironment
resolved_backend.rs: enum ResolvedBackend { Drm, Nested, Headless }
resolved_backend.rs: impl ResolvedBackend: fn choose(choice: BackendChoice, environment: &DisplayEnvironment) -> Self
running_services.rs: impl RunningServices<Message>: fn restart_count(&self, name: &str) -> u32
running_services.rs: impl RunningServices<Message>: fn shutdown(self, timeout: Duration)
running_services.rs: impl RunningServices<Message>: fn supervise<Task, TaskFuture>(&self, name: &str, task: Task) where Message: Send + 'static, Task: Fn(Sender<Message>) -> TaskFuture + Send + 'static, TaskFuture: Future<Output =()> + Send + 'static,
running_services.rs: struct RunningServices<Message>
services_runtime.rs: impl ServicesRuntime: fn start<Message>(self) -> ServicesStart<Message>
services_runtime.rs: struct ServicesRuntime
services_runtime_error.rs: struct ServicesRuntimeError
session_environment.rs: impl SessionEnvironment: fn command(&self, program: &str) -> Command
session_environment.rs: impl SessionEnvironment: fn publication(&self) -> Option<Command>
session_environment.rs: impl SessionEnvironment: fn publish(&self) -> Option<PublishedEnvironment>
session_environment.rs: impl SessionEnvironment: fn variables(&self) -> Vec<(&'static str, String)>
session_environment.rs: impl SessionEnvironment: fn withdrawal(&self) -> Option<Command>
session_environment.rs: struct SessionEnvironment
```

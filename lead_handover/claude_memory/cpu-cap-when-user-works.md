---
name: cpu-cap-when-user-works
description: "One core (taskset -c 10) while the human works; 2026-12-23 they allowed the full laptop (all 14 cores) until they ask for CPU back; one test-running job at a time regardless"
metadata:
  node_type: memory
  type: feedback
  originSessionId: 61657d6b-b6d8-4774-b765-2a9254418f3d
  modified: 2026-12-10T12:38:40.761Z
---

When the user works on the laptop (Intel Core Ultra 7 255U, 14 CPUs), agent work must leave them the CPU.
- On 2026-12-07 they asked for a 50% cap.
- On 2026-12-10 they settled on two tasks at once with 2 cores each, for the 4 or 5 hours they work in another account. Their reasoning: the agents themselves need only the network; compiling is what takes the CPU.

**Why:** agents building and testing Rust in parallel make the laptop unusable for the user's own work.

**How to apply:**
- Run each task's pipeline under `taskset -c 8-9 nice -n 19` or `taskset -c 10-11 nice -n 19`.
- Run its `lead_task merge` and any `scripts/check` on the same pair.
- Children inherit the pinning, and cargo and libtest then see 2 CPUs.
- To move running work, use `taskset -a -c -p <cpus> <pid>` on each process of the old set.
- CPUs 0-3 are the two performance cores. 4-11 are efficiency cores; 12-13 are slow low-power cores.
- Skip stress loops.
- On 2026-12-13 (a weekend) they said the laptop is free to use: no pinning until they say they work again.
- The cap lasts until the user says they are done. The 2026-12-10 block ended when they paused the session until the week of 2026-12-14; when work resumes, ask in one line whether they are using the laptop before taking more than these cores.
- The older systemd way (`systemctl --user set-property --runtime <unit> CPUQuota=...`) also caps the Claude app's own interface, and quota throttling stalls timing tests.

- On 2026-12-16 the user said agents may use 2 cores, then that two pipelines may run at once: two tasks, `taskset -c 8-9` and `taskset -c 10-11`, nice 19.
Related: [[limit-parallel-role-runs]].

- On 2026-12-20 the user said: one core only, for everything (compiling, checks, tests, subagents' builds), because they work on other projects. Use `taskset -c 10 nice -n 19` for every build/check/pipeline; so only one pipeline at a time. This replaces the 2x2-core rule until they say otherwise.
- Pin from the lead only (taskset on the pipeline command; children inherit). Do not ask roles to pin themselves: on 2026-12-20/21 a role prefixed its checks with taskset/nice, hit an approval prompt in the unattended run and stalled (T-1056). claude_pipeline.sh's note now says to run the scripts as they are.
- On 2026-12-22 the user said they finished work and Claude may use the laptop; they will come back and ask for "more CPU for work account" (their work account is `fairmay`, tty4). Until then: `taskset -c 2-13 nice -n 19`, at most two pipelines. When they ask, repin running work to core 10 with `taskset -a -cp 10 <pid>` over each pipeline's process tree, and go back to one pipeline.
- While another user holds the active seat0 session, logind removes this user's ACL on /dev/dri/renderD128 and QEMU egl-headless fails ("no drm render node available"): VM scenario runs wait until `loginctl show-session 3 -p Active` says yes.
- 2026-12-22 evening: two pipelines plus a merge check on the same cores 2-13 pushed load to ~50 and tests took 19 min; a timing test (captured_output process group within 4 s) failed. With two jobs, give each its own half: pipelines on `taskset -c 2-7`, merges and lead checks on `taskset -c 8-13`.
- 2026-12-23: even with split cores, two pipelines' test suites at once fail the nested-session tests (NoAnnouncement): both start nested sessions in the same host kwin/GPU, which core pinning does not separate. Run only ONE pipeline or merge check with tests at a time; a second may only do non-test work (briefs, reading).
- 2026-12-23 ~00:30 UTC the human said: if you need the full laptop's resources, you can use them now. So: no taskset (all 14 cores), nice 19, still one test-running job at a time (nested-session collisions). Back to one core when they ask for CPU for their work account.
- 2026-12-23 the human moved the lead to a second laptop dedicated to this work (the first one is their daily work machine). On the second laptop: all cores, nice 19, still one test-running job at a time; check its core count and seat session before VM runs. If a session runs on the first laptop again, go back to one core.

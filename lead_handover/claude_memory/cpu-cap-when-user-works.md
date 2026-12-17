---
name: cpu-cap-when-user-works
description: "When the user works on the laptop: two tasks at once, 2 cores each (taskset -c 8-9 and 10-11, nice 19)"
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

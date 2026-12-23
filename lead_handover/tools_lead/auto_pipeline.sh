#!/usr/bin/env bash
set -u
task=$1
mkdir /home/oleg/Documents/git/openLDE/target/pipeline_lock_$task 2>/dev/null || { echo "=== $task already running"; exit 0; }
shift
cd /home/oleg/Documents/git/openLDE/target/worktrees/$task || exit 9
author="lead (claude-opus-5-5)"
note="${EXTRA:-} The pipeline is already pinned to one CPU core by the lead: run scripts/check, scripts/test and cargo exactly as AGENTS.md shows, with no taskset, nice or -j prefix (those need approval and stall an unattended run). Never start a pgrep, sleep or until watcher loop; nothing may keep running after your final report. Scratch files under target/, never in /tmp. Commit, then update the baton last and commit it too."
step() { echo "=== $(date -u +%H:%M) $*"; "$@"; local code=$?; echo "=== exit $code"; return $code; }
role() { local who=$1 model=$2 text=$3; step scripts/run_role $who "$text $note" || return 1; step scripts/lead_task --author "$author" route $task $who; }
for stage in "$@"; do
  case $stage in
    author) role test_author claude-sonnet-5-5 "$task: write the brief's acceptance tests, failing, each marked #[ignore = \"$task: failing until implemented\"] (ADR-0019), with the smallest stubs needed to compile. Delete no test file. Change no implementation beyond the stubs." || exit 1 ;;
    implement) role implementer claude-sonnet-5-5 "$task: implement the brief so all tests pass with -- --include-ignored; update the crate page and its public-interface block. Do not edit tests, and leave every #[ignore] marker in place: the enable step removes them; verify with cargo test -- --include-ignored." || exit 2 ;;
    step_b) role implementer claude-sonnet-5-5 "$task, step B of its order of work. Do not edit tests." || exit 2 ;;
    step_c) role test_author claude-sonnet-5-5 "$task, step C of its order of work: move every copy to the helper. Assertions and deadlines stay." || exit 3 ;;
    enable) step scripts/lead_task --author "$author" enable $task || { git checkout -q -- crates; exit 5; }; git add -A; git commit -q -m "$task: acceptance tests enabled (ADR-0019)" 2>/dev/null; true ;;
    review) role reviewer any "$task, review, diff base: main (git diff main...HEAD). Apply the reviewer bar in your role prompt (Q-0019)." || exit 4 ;;
    review_cross) step scripts/run_role reviewer "$task, review, diff base: main (git diff main...HEAD). Read the routing in tasks.json for who wrote the tests and code. Apply the reviewer bar in your role prompt (Q-0019). $note" || exit 4; step scripts/lead_task --author "$author" route $task reviewer ;;
  esac
done
echo "=== pipeline done"

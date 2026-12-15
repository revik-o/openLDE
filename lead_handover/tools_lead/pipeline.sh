#!/usr/bin/env bash
set -u
task=$1
cd /home/oleg/Documents/git/openLDE/target/worktrees/$task || exit 9
author="lead (claude-opus-5-5)"
step() { echo "=== $(date -u +%H:%M) $*"; "$@"; local code=$?; echo "=== exit $code"; return $code; }
step scripts/run_role test_author $task || exit 1
step scripts/lead_task --author "$author" route $task test_author || exit 2
step scripts/run_role implementer $task || exit 3
step scripts/lead_task --author "$author" route $task implementer || exit 4
step scripts/lead_task --author "$author" enable $task || exit 5
OPENLDE_SAME_VENDOR_REVIEW=Q-0028 step scripts/run_role reviewer $task || exit 6
step scripts/lead_task --author "$author" route $task reviewer || exit 7
echo "=== pipeline done"

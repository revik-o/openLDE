#!/usr/bin/env bash
set -uo pipefail
cd "$(dirname "$0")/.."
until [ -f docs/state/STOP ]; do
  scripts/run_role lead "Follow the resume-session skill, complete exactly one task, then follow the close-session skill." \
    >> docs/state/sessions.log || sleep 600
done

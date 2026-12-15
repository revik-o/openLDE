#!/bin/bash
set -u
cd "/home/oleg/Documents/git/openLDE/target/worktrees/$1" || exit 2
git merge -q main -m "$1: merge main" >/dev/null 2>&1
conflicted=$(git diff --name-only --diff-filter=U)
others=$(echo "$conflicted" | grep -v -x -e "" -e docs/state/CURRENT.md -e docs/state/QUESTIONS.md -e 'docs/state/journal/.*')
if [ -n "$others" ]; then
  echo "STOP: conflicts outside the state files:"; echo "$others"; exit 1
fi
echo "$conflicted" | grep -q -x docs/state/CURRENT.md && git checkout -q --ours docs/state/CURRENT.md
python3 - <<'P' || exit 1
import re
from pathlib import Path
for p in [Path('docs/state/QUESTIONS.md'), *Path('docs/state/journal').glob('*.md')]:
    s = p.read_text()
    if '<<<<<<<' not in s: continue
    s = re.sub(r'<<<<<<< [^\n]*\n(.*?)=======\n(.*?)>>>>>>> [^\n]*\n', lambda m: m.group(2).rstrip('\n') + '\n\n' + m.group(1), s, flags=re.S)
    assert '<<<<<<<' not in s, p
    p.write_text(s)
P
if git grep -n -I -e '^<<<<<<< ' -e '^>>>>>>> ' -- . ':!target' >/dev/null; then echo "STOP: markers left"; exit 1; fi
git add -A; git commit -q --no-edit 2>/dev/null
git merge-base --is-ancestor main HEAD && echo merged

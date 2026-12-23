#!/bin/bash
set -eu
cd /home/oleg/Documents/git/openLDE
task=$1
scripts/lead_task --author "lead (claude-opus-5-5)" start --worktree --base main "$task" | tail -1
worktree=target/worktrees/$task
mkdir -p "$worktree/target/debug"
for directory in deps build .fingerprint; do cp -al "target/debug/$directory" "$worktree/target/debug/"; done
names=$(cargo metadata --no-deps --format-version 1 | python3 -c "import json,sys
data=json.load(sys.stdin)
found=set()
for package in data['packages']:
    found.add(package['name'].replace('-','_'))
    found.update(target['name'].replace('-','_') for target in package['targets'])
print(' '.join(sorted(found)))")
cd "$worktree/target/debug"
for name in $names; do rm -rf deps/$name-* deps/lib$name-* .fingerprint/$name-* build/$name-*; done
rm -rf .fingerprint/openlde_* .fingerprint/code_style_check-* build/openlde_*
echo "warmed $worktree"

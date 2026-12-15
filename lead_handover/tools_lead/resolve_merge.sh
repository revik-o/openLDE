#!/usr/bin/env bash
set -eu
cd "$1"
if git diff --name-only --diff-filter=U | grep -qx docs/roadmap/tasks.json; then
python3 - <<'PY'
import json,subprocess
main=json.loads(subprocess.check_output(['git','show','MERGE_HEAD:docs/roadmap/tasks.json']))
base=json.loads(subprocess.check_output(['git','show',subprocess.check_output(['git','merge-base','HEAD','MERGE_HEAD']).decode().strip()+':docs/roadmap/tasks.json']))
ours=json.loads(subprocess.check_output(['git','show','HEAD:docs/roadmap/tasks.json']))
b={t['id']:t for t in base['tasks']}
o={t['id']:t for t in ours['tasks']}
ids={t['id'] for t in main['tasks']}
main['tasks']=[o[t['id']] if t['id'] in o and o[t['id']]!=b.get(t['id']) else t for t in main['tasks']]
for t in ours['tasks']:
    if t['id'] not in ids and t['id'] not in b:
        main['tasks'].append(t); print('added',t['id'])
json.dump(main,open('docs/roadmap/tasks.json','w'),indent=2,ensure_ascii=False)
open('docs/roadmap/tasks.json','a').write("\n")
PY
git add docs/roadmap/tasks.json
fi
for f in $(git diff --name-only --diff-filter=U); do
  case $f in
    docs/state/CURRENT.md) git checkout --ours "$f" ;;
    docs/state/QUESTIONS.md|docs/state/journal/*)
      git show :1:"$f" > target/merge_base 2>/dev/null || : > target/merge_base
      git show :2:"$f" > target/merge_ours 2>/dev/null || : > target/merge_ours
      git show :3:"$f" > target/merge_theirs
      git merge-file --union -p target/merge_ours target/merge_base target/merge_theirs > "$f" ;;
    *) echo "unresolved: $f"; exit 3 ;;
  esac
  git add "$f"
done
git commit -q --no-edit
git log --oneline -1

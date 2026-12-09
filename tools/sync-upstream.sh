#!/usr/bin/env bash
# Merge the original larp (larpcity/larp) into this fork's branch and keep our changes.
#   tools/sync-upstream.sh [upstream-branch]     default: amd-test (the AMD channel); main is the NVIDIA stable one
# Our change is the LARP_RPF_PATCH feature (see FORK.md). A plain merge keeps our commits; this script adds the checks around it.
set -euo pipefail
UP_URL="${UPSTREAM_URL:-https://github.com/larpcity/larp.git}"
UP_BRANCH="${1:-${UPSTREAM_BRANCH:-amd-test}}"
cd "$(git rev-parse --show-toplevel)"

git remote get-url upstream >/dev/null 2>&1 || git remote add upstream "$UP_URL"
[ -z "$(git status --porcelain --untracked-files=no)" ] || { echo "The working tree has uncommitted changes: commit or stash them first."; exit 1; }
here="$(git branch --show-current)"
[ -n "$here" ] || { echo "Not on a branch."; exit 1; }

git fetch --no-tags upstream "$UP_BRANCH"
behind="$(git rev-list --count "HEAD..upstream/$UP_BRANCH" 2>/dev/null || git rev-list --count "HEAD..FETCH_HEAD")"
if [ "$behind" = "0" ]; then echo "$here already contains upstream/$UP_BRANCH."; exit 0; fi
echo "upstream/$UP_BRANCH has $behind commits $here does not."

if ! git merge --no-ff -m "Merge upstream/$UP_BRANCH into $here" "upstream/$UP_BRANCH"; then
  echo
  echo "The merge stopped on conflicts in:"
  git diff --name-only --diff-filter=U | sed 's/^/  /'
  echo
  echo "Our code is in crates/larp-hle/src/modules/dstorage/rpf_patch.rs (a file upstream does not have) and three hooks in"
  echo "dstorage.rs: 'mod rpf_patch;', 'patched' on struct File (+ File::new), and the 'LARP_RPF_PATCH' block in execute()."
  echo "Keep both sides of any hunk that touches them, then: git add <files> && git commit"
  echo "Undo it all with: git merge --abort"
  exit 2
fi

# The merge went through: make sure our hooks are all still there.
f=crates/larp-hle/src/modules/dstorage.rs
ok=1
[ -f crates/larp-hle/src/modules/dstorage/rpf_patch.rs ] || { echo "missing: dstorage/rpf_patch.rs"; ok=0; }
grep -q '^mod rpf_patch;' $f            || { echo "missing in dstorage.rs: mod rpf_patch;"; ok=0; }
grep -q 'rpf_patch::file_has_entries' $f || { echo "missing in dstorage.rs: the file_has_entries call"; ok=0; }
grep -q 'rpf_patch::lookup' $f           || { echo "missing in dstorage.rs: the lookup call in execute()"; ok=0; }
grep -q 'patched' $f                     || { echo "missing in dstorage.rs: the 'patched' field of File"; ok=0; }
if [ $ok = 0 ]; then echo "The merge is committed but lost part of our hook: fix it before building (git reset --hard HEAD~1 undoes the merge)."; exit 3; fi
echo "Merged. Our LARP_RPF_PATCH hooks are intact. Next: cargo test -p larp-hle --lib dstorage, then push."

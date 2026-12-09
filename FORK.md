# This fork

A fork of [larpcity/larp](https://github.com/larpcity/larp) with one addition: **`LARP_RPF_PATCH`**, which serves chosen
archive reads from replacement files so a car pack needs no rebuilt `levels.rpf` (see [docs/rpf-patch.md](docs/rpf-patch.md)).

| What | Where |
|---|---|
| The feature | `crates/larp-hle/src/modules/dstorage/rpf_patch.rs` (ours alone: upstream has no such file) |
| Three hooks | `dstorage.rs`: `mod rpf_patch;`, the `patched` field of `File` (and `File::new`), the `LARP_RPF_PATCH` block in `execute()` |
| Our branch | `vida-rpf`, the only branch: larpcity's `main` merged in, our commits kept (first based on `release/amd-v1.3.0`, `5abf5e3`) |
| Car packs | several at once: `LARP_RPF_PATCH` / `car =` take packs separated by `;` (`car = cars\VIda-R34; cars\VIda-RAV4`), launcher block in `tools/launch-car.ps1`; packs are not in this repo (see docs/rpf-patch.md) |
| Build | `.github/workflows/build-rpf-patch.yml`: tests the module, builds `larp.exe`, uploads it as the `larp-fork` artifact |

## Keeping up with the original larp

```
tools\sync-upstream.ps1                 # Windows;  tools/sync-upstream.sh on Linux/macOS
tools\sync-upstream.ps1 -Branch amd-test    # follow the AMD channel instead (default: main)
```

It adds the remote `upstream`, fetches the branch, and merges it into the branch you are on with a merge commit, so our
commits stay as they are. Afterwards it checks that all our hooks are still in `dstorage.rs` (exit code 3 if a merge
dropped one). On a conflict it lists the files and stops (exit code 2): keep both sides of any hunk that touches the three
hooks, `git add`, `git commit`. `git merge --abort` undoes it.

`.github/workflows/sync-upstream.yml` does the same every Monday (and on demand) and, when the merge is clean, pushes it and
builds. On a conflict it opens an issue instead. Scheduled workflows only run on the **default** branch: make `vida-rpf`
the fork's default branch (Settings > Branches).

Everything of ours that could conflict is kept to three small hunks; the rest is new files.

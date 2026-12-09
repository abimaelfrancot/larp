# Merge the original larp (larpcity/larp) into this fork's branch and keep our changes (Windows).
#   tools\sync-upstream.ps1 [-Branch main]     main = larpcity's main line (default), amd-test = the AMD channel
param([string]$Branch = $(if ($env:UPSTREAM_BRANCH) { $env:UPSTREAM_BRANCH } else { 'main' }))
$ErrorActionPreference = 'Stop'
Set-Location (git rev-parse --show-toplevel)
$url = if ($env:UPSTREAM_URL) { $env:UPSTREAM_URL } else { 'https://github.com/larpcity/larp.git' }
git remote get-url upstream 2>$null | Out-Null
if ($LASTEXITCODE -ne 0) { git remote add upstream $url }
if (git status --porcelain --untracked-files=no) { throw 'The working tree has uncommitted changes: commit or stash them first.' }
$here = git branch --show-current
if (-not $here) { throw 'Not on a branch.' }
git fetch --no-tags upstream $Branch
if ($LASTEXITCODE) { throw 'git fetch failed' }
$behind = [int](git rev-list --count "HEAD..upstream/$Branch")
if ($behind -eq 0) { Write-Host "$here already contains upstream/$Branch."; return }
Write-Host "upstream/$Branch has $behind commits $here does not."
git merge --no-ff -m "Merge upstream/$Branch into $here" "upstream/$Branch"
if ($LASTEXITCODE) {
    Write-Host ''
    Write-Host 'The merge stopped on conflicts in:' -ForegroundColor Yellow
    git diff --name-only --diff-filter=U | ForEach-Object { "  $_" }
    Write-Host ''
    Write-Host 'Our code is crates/larp-hle/src/modules/dstorage/rpf_patch.rs (upstream has no such file) and three hooks in dstorage.rs:'
    Write-Host "  'mod rpf_patch;', 'patched' on struct File (and File::new), and the LARP_RPF_PATCH block in execute()."
    Write-Host 'Keep both sides of any hunk that touches them, then: git add <files>; git commit.  Undo: git merge --abort'
    exit 2
}
$f = 'crates/larp-hle/src/modules/dstorage.rs'
$text = Get-Content -Raw $f
$missing = @()
if (-not (Test-Path 'crates/larp-hle/src/modules/dstorage/rpf_patch.rs')) { $missing += 'dstorage/rpf_patch.rs' }
foreach ($needle in 'mod rpf_patch;', 'rpf_patch::file_has_entries', 'rpf_patch::lookup', 'patched') {
    if (-not $text.Contains($needle)) { $missing += "dstorage.rs: $needle" }
}
if ($missing) { Write-Host ('The merge is committed but lost part of our hook: ' + ($missing -join ', ')) -ForegroundColor Red; Write-Host 'Fix it before building (git reset --hard HEAD~1 undoes the merge).'; exit 3 }
Write-Host 'Merged. Our LARP_RPF_PATCH hooks are intact. Next: cargo test -p larp-hle --lib dstorage, then push.' -ForegroundColor Green

# Optional: larp.exe reads `car =` from options.ini itself; this sets LARP_RPF_PATCH from it in a launcher instead.
# options.ini `car = <pack>[, <pack> ...]` (`;` starts a comment there) -> LARP_RPF_PATCH.
# A pack is a folder (its patches.txt) or a manifest, relative to the larp folder or a full path. Paste into launch.ps1
# in place of its single-car block, or dot-source it after $opt and $here are set.
if ($opt['car'] -ne 'off') {
    $parts = @()
    foreach ($c in ($opt['car'] -split '[,;]')) {
        $c = $c.Trim().Trim('"')
        if (-not $c) { continue }
        $p = if ([System.IO.Path]::IsPathRooted($c)) { $c } else { Join-Path $here $c }
        if (Test-Path -LiteralPath $p -PathType Container) { $p = Join-Path $p 'patches.txt' }
        if (-not (Test-Path -LiteralPath $p)) { throw "options.ini: car = $($opt['car']): $p was not found" }
        $parts += $p
    }
    if ($parts.Count) { $env:LARP_RPF_PATCH = $parts -join ';' }
}

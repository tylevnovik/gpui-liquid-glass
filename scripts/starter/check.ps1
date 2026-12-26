# Use -Native for the starter or -Delivery for the app's own acceptance cases.
[CmdletBinding()]
param([switch] $Native, [switch] $Delivery)

$ErrorActionPreference = 'Stop'
$template = '@template@'
$starterTests = '@tests@'.Split(',')

function Read-AppCases {
    $raw = [IO.File]::ReadAllText((Join-Path $PSScriptRoot 'acceptance.json'))
    if (-not $raw.TrimStart().StartsWith('[')) { throw 'Use a JSON array in acceptance.json.' }
    $cases = @($raw | ConvertFrom-Json | ForEach-Object { $_ })
    if (-not $cases.Count) {
        throw 'No application cases. Add expect, test and frame to acceptance.json. See AGENTS.md. Use -Native for the starter alone.'
    }
    $custom = $false
    foreach ($item in $cases) {
        if ($item.expect -isnot [string] -or [string]::IsNullOrWhiteSpace($item.expect) -or
            $item.test -isnot [string] -or $item.test -notmatch '^\w+(::\w+)*\z' -or
            $item.frame -isnot [string] -or $item.frame -notmatch '^[\w-]+\z') {
            throw 'Each entry needs an expectation, exact Rust test name and PNG stem without path or extension. See AGENTS.md.'
        }
        if ($starterTests -cnotcontains ($item.test -split '::')[-1]) { $custom = $true }
    }
    if (-not $custom) { throw 'Only starter tests were named. Add a test for at least one requirement of this application.' }
    return $cases
}

function Test-AppCases {
    param([object[]]$Cases, [string[]]$OutputLines)
    $passed = foreach ($line in $OutputLines) {
        if ($line -cmatch '^test (\S+) \.\.\. ok\s*$') { $Matches[1] }
    }
    foreach ($item in $Cases) {
        if ($passed -cnotcontains $item.test) {
            throw "No passing test named $($item.test). Use the full name printed by cargo test. Ignored tests do not count."
        }
    }
}

function Invoke-AppCargo {
    param([string[]] $Arguments)
    & cargo @Arguments
    if ($LASTEXITCODE -ne 0) {
        throw "cargo $($Arguments -join ' ') failed ($LASTEXITCODE). Fix the first diagnostic and rerun this check."
    }
}

function Test-AppRenderer {
    # Check Cargo's actual resolution. A [patch] inside a dependency is ignored.
    $tree = Invoke-AppCargo @('tree', '--locked', '--depth', '0', '--prefix', 'none',
        '--format', '{p}|{f}', '--color', 'never', '-i', 'gpui-liquid-glass', '-i', 'gpui_renderer_d3d11')
    $lib = @($tree | Where-Object { $_ -like 'gpui-liquid-glass *' })
    $gpu = @($tree | Where-Object { $_ -like 'gpui_renderer_d3d11 *' })
    if ($lib.Count -ne 1 -or $lib[0] -notmatch '^gpui-liquid-glass v\S+ \((.+)\)\|(.*)$') {
        throw 'Expected one local gpui-liquid-glass dependency. Inspect cargo tree -d.'
    }
    $expected = Join-Path $Matches[1] 'vendor/gpui_renderer_d3d11'
    if ($Matches[2].Split(',') -contains 'capture') {
        throw 'Remove capture from the default build. Enable it only with --features capture.'
    }
    if ($gpu.Count -ne 1 -or $gpu[0] -notmatch '^gpui_renderer_d3d11 v0\.3\.0 \((.+)\)\|(.*)$') {
        throw 'Restore the [patch.crates-io] entry in the application workspace root.'
    }
    $features = $Matches[2].Split(',')
    if ([IO.Path]::GetFullPath($Matches[1]) -ne [IO.Path]::GetFullPath($expected) -or
        $features -notcontains 'liquid-glass' -or $features -contains 'test-support') {
        throw 'Use the renderer in the same checkout. Keep test-support out of the default build.'
    }
    Write-Host 'Checked local renderer and default features.'
}

function Test-AppWindow {
    param([object[]]$Cases)
    $folder = Join-Path $PSScriptRoot ('captures/' + [guid]::NewGuid().ToString('N'))
    $null = [IO.Directory]::CreateDirectory((Split-Path -Parent $folder))
    $snapshot = $env:GLASS_SNAPSHOT
    $size = $env:GLASS_SNAPSHOT_SIZE
    try {
        $env:GLASS_SNAPSHOT = $null
        $env:GLASS_SNAPSHOT_SIZE = $null
        $run = @('run', '--locked', '--features', 'capture')
        if ($template -eq 'quick') {
            $null = [IO.Directory]::CreateDirectory($folder)
            $frames = @('1060x720', '720x500')
            foreach ($frame in $frames) {
                $env:GLASS_SNAPSHOT = Join-Path $folder "$frame.png"
                $env:GLASS_SNAPSHOT_SIZE = $frame
                Invoke-AppCargo $run
            }
        } else {
            $frames = if ($template -eq 'workspace') {
                'wide', 'saved-dark', 'hidden-saved', 'empty', 'compact-list', 'compact-detail', 'filtered', 'error-solid', 'recovered'
            } elseif ($template -eq 'planner') {
                'wide', 'split', 'empty', 'search', 'agenda', 'compact', 'compact-detail', 'solid'
            } else {
                'initial', 'draft', 'confirm', 'compact-dark', 'applied-solid'
            }
            Invoke-AppCargo ($run + @('--', '--verify', $folder))
            if ($template -eq 'planner' -and (Test-Path -LiteralPath (Join-Path $folder 'decision.png'))) {
                $frames += 'decision', 'compact-decision', 'replaced'
            }
        }
        # A new design may replace the entire sample flow. Check exactly the
        # evidence requested, always in the directory created for this run.
        if ($Cases.Count) { $frames = @($Cases.frame | Sort-Object -Unique) }
        foreach ($frame in $frames) {
            $path = Join-Path $folder "$frame.png"
            if (-not (Test-Path -LiteralPath $path -PathType Leaf)) { throw "Replay did not emit $frame.png in $folder" }
            $stream = [IO.File]::OpenRead($path)
            try {
                $header = [byte[]]::new(16)
                if ($stream.Length -lt 100 -or $stream.Read($header, 0, 16) -ne 16 -or
                    [BitConverter]::ToString($header) -ne '89-50-4E-47-0D-0A-1A-0A-00-00-00-0D-49-48-44-52') {
                    throw "Expected a PNG frame in $path"
                }
            } finally { $stream.Dispose() }
        }
        if ($Cases.Count) {
            $evidence = @{template = $template; cases = $Cases; frames = $frames} | ConvertTo-Json -Depth 5
            [IO.File]::WriteAllText((Join-Path $folder 'evidence.json'), $evidence, [Text.UTF8Encoding]::new($false))
            Write-Host "Matched $($Cases.Count) declared cases. Review their assertions, images and any omitted requirements."
        }
        Write-Host "Inspect $($frames.Count) frames in $folder"
    } finally {
        $env:GLASS_SNAPSHOT = $snapshot
        $env:GLASS_SNAPSHOT_SIZE = $size
    }
}

Push-Location -LiteralPath $PSScriptRoot
try {
    $cases = @()
    if ($Delivery) { $cases = @(Read-AppCases) }
    if (-not (Test-Path -LiteralPath 'Cargo.lock')) {
        Invoke-AppCargo @('generate-lockfile')
    }
    Test-AppRenderer
    Invoke-AppCargo @('fmt', '--', '--check')
    Invoke-AppCargo @('check', '--locked', '--all-targets')
    $lines = @(Invoke-AppCargo @('test', '--locked', '--all-targets', '--all-features', '--color', 'never', '--', '--color', 'never', '--format', 'pretty') |
        ForEach-Object { Write-Host $_; $_ })
    if ($Delivery) { Test-AppCases -Cases $cases -OutputLines $lines }
    Invoke-AppCargo @('clippy', '--locked', '--all-targets', '--all-features', '--', '-D', 'warnings')
    if ($Native -or $Delivery) {
        Test-AppWindow -Cases $cases
        if (-not $Delivery) {
            Write-Host 'Starter smoke test only. No application requirements verified. Add acceptance.json entries and run .\check.ps1 -Delivery.'
        }
    } else {
        Write-Host 'Source checks only. Use -Native for the sample or -Delivery for application checks.'
    }
} finally {
    Pop-Location
}

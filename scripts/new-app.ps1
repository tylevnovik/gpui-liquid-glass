[CmdletBinding()]
param(
    [Parameter(Mandatory, Position = 0)]
    [string] $Destination,
    [ValidatePattern('^[a-zA-Z][a-zA-Z0-9_-]{0,63}$')]
    [string] $Name = 'glass-starter',
    [ValidateSet('quick', 'workspace', 'settings', 'planner')]
    [string] $Template = 'quick',
    [switch] $Chinese
)

$ErrorActionPreference = 'Stop'
$library = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
$target = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Destination)
if (Test-Path -LiteralPath $target) {
    throw "Destination already exists. Choose a new directory to keep existing files intact."
}

# Use relative paths in the generated manifest, including on Windows.
$parent = Split-Path -Parent $target
if (-not (Test-Path -LiteralPath $parent -PathType Container)) {
    throw "Parent folder does not exist: $parent"
}
if ([IO.Path]::GetPathRoot($library) -ne [IO.Path]::GetPathRoot($target)) {
    throw 'Create the starter on the same volume as the library for a portable relative dependency.'
}
$Template = $Template.ToLowerInvariant()
$first = switch ($Template) {
    'quick' {
        'Start in `src/main.rs`. Change the backdrop or choices. This minimal app captures two sizes only. Add a replay for new behavior, or start from the settings or workspace template.'
    }
    'workspace' {
        'Use this for a reader. For time slots, cross-filter totals and conflict confirmation start with the planner. Edit `src/content.rs` for data and `src/words.rs` for CHINESE and product terms. Keep two permanent IDs for navigation. Extend `src/model.rs` for new behavior. Connect it in `src/main.rs`, `src/view.rs` and `src/replay.rs`. Saving notes is session-only.'
    }
    'planner' {
        'Start in `src/content.rs` with the product labels, two days and typed sessions. Keep the same title on different dates under different IDs. Use `src/model.rs` for totals and conflict rules, `src/main.rs` for decisions and keys, `src/view.rs` for the compact layout. Test both days and confirm or cancel a replacement in `src/replay.rs`. The plan is session-only.'
    }
    'settings' {
        'Start in `src/model.rs`. Adapt the draft fields and tests, then the preview and controls in `src/view.rs`. Keep commands and dialog decisions in `src/main.rs`. Verify in `src/replay.rs`. Apply is session-only. If adding persistence, mark a snapshot applied only after a successful write.'
    }
}
$source = Join-Path $library 'scripts/starter'
$guide = [IO.File]::ReadAllText((Join-Path $source 'AGENTS.md.in'))
$check = [IO.File]::ReadAllText((Join-Path $source 'check.ps1'))
$appSource = Join-Path $target 'src'
$null = [IO.Directory]::CreateDirectory($appSource)
Push-Location -LiteralPath $target
try {
    $path = (Resolve-Path -LiteralPath $library -Relative).Replace('\','/')
    $support = ''
    $capture = '"gpui-liquid-glass/capture"'
    if ($Template -ne 'quick') {
        $support = 'anyhow = { version = "1", optional = true }'
        $capture += ', "dep:anyhow"'
    }
    $manifest = @"
[package]
name = "$Name"
version = "0.1.0"
edition = "2024"
publish = false

[dependencies]
gpui-liquid-glass = { path = "$path", default-features = false }
$support

[features]
capture = [$capture]

[patch.crates-io]
gpui_renderer_d3d11 = { path = "$path/vendor/gpui_renderer_d3d11" }

[profile.dev]
debug = 0

[workspace]
"@
    $guide = $guide.Replace('@name@', $Name).Replace('@template@', $Template)
    $guide = $guide.Replace('@first@', $first).Replace('@library@', $path)
    $check = $check.Replace('@template@', $Template)
    $utf8 = [Text.UTF8Encoding]::new($false)
    [IO.File]::WriteAllText((Join-Path $target 'Cargo.toml'), "$manifest`n", $utf8)
    [IO.File]::WriteAllText((Join-Path $target 'AGENTS.md'), $guide, $utf8)
    [IO.File]::WriteAllText((Join-Path $target 'acceptance.json'), "[]`n", $utf8)
    [IO.File]::WriteAllText((Join-Path $target '.gitignore'), "/target/`n/captures/`n", $utf8)
    if ($Template -eq 'quick') {
        Copy-Item -LiteralPath (Join-Path $library 'examples/quick_start.rs') -Destination (Join-Path $appSource 'main.rs')
    } else {
        Get-ChildItem -LiteralPath (Join-Path $library "examples/$Template") -File -Filter '*.rs' |
            Copy-Item -Destination $appSource
    }
    # Localize controls separately from user-provided records. Planner already
    # uses Chinese. The quick example is a single source file.
    if ($Chinese -and $Template -ne 'planner') {
        $module = if ($Template -eq 'quick') { 'main.rs' } else { 'words.rs' }
        $labels = Join-Path $appSource $module
        $words = [IO.File]::ReadAllText($labels)
        $switch = 'const CHINESE: bool = false;'
        if (-not $words.Contains($switch)) { throw "Check the language setting in $module." }
        [IO.File]::WriteAllText($labels, $words.Replace($switch, 'const CHINESE: bool = true;'), $utf8)
    }
    # Remember the original test names. A task check should exercise something
    # the caller asked for beyond the assertions that ship with the example.
    $tests = foreach ($file in Get-ChildItem -LiteralPath $appSource -Filter '*.rs' -File) {
        foreach ($match in [regex]::Matches([IO.File]::ReadAllText($file.FullName), '#\[test\]\s+fn\s+(\w+)')) {
            $match.Groups[1].Value
        }
    }
    $check = $check.Replace('@tests@', ($tests -join ','))
    [IO.File]::WriteAllText((Join-Path $target 'check.ps1'), $check, $utf8)
    $entry = Join-Path $appSource 'main.rs'
    [IO.File]::AppendAllText($entry, "`n#[cfg(test)]`nmod acceptance;`n", $utf8)
    Copy-Item -LiteralPath (Join-Path $source 'acceptance.rs.in') -Destination (Join-Path $appSource 'acceptance.rs')
} finally {
    Pop-Location
}
Write-Output "Created $target"
Write-Output "Run cargo run --manifest-path `"$(Join-Path $target 'Cargo.toml')`""
Write-Output "Starter smoke test: & `"$(Join-Path $target 'check.ps1')`" -Native"
Write-Output 'After adapting the app, map requested behavior in acceptance.json and run check.ps1 -Delivery.'

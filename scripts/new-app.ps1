[CmdletBinding()]
param(
    [Parameter(Mandatory, Position = 0)]
    [string] $Destination,
    [ValidatePattern('^[a-zA-Z][a-zA-Z0-9_-]{0,63}$')]
    [string] $Name = 'glass-starter'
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
$null = [IO.Directory]::CreateDirectory((Join-Path $target 'src'))
Push-Location -LiteralPath $target
try {
    $path = (Resolve-Path -LiteralPath $library -Relative).Replace('\','/')
    $manifest = @"
[package]
name = "$Name"
version = "0.1.0"
edition = "2024"
publish = false

[dependencies]
gpui-liquid-glass = { path = "$path", default-features = false }

[features]
capture = ["gpui-liquid-glass/capture"]

[patch.crates-io]
gpui_renderer_d3d11 = { path = "$path/vendor/gpui_renderer_d3d11" }

[profile.dev]
debug = 0

[workspace]
"@
    $guide = @"
# Building $Name

Start with src/main.rs. Follow [the component recipes]($path/docs/components.md),
[the design guide]($path/docs/design.md) and [the library guidelines]($path/AGENTS.md).
Keep application data here. Use the same crate and renderer revision.

Run cargo run to preview the application. Check cargo fmt -- --check and
cargo clippy --all-targets --all-features -- -D warnings before handoff.
Document setup, interactions and native captures. Never publish private data.
"@
    $utf8 = [Text.UTF8Encoding]::new($false)
    [IO.File]::WriteAllText((Join-Path $target 'Cargo.toml'), "$manifest`n", $utf8)
    [IO.File]::WriteAllText((Join-Path $target 'AGENTS.md'), "$guide`n", $utf8)
    [IO.File]::WriteAllText((Join-Path $target '.gitignore'), "/target/`n/captures/`n", $utf8)
    Copy-Item -LiteralPath (Join-Path $library 'examples/quick_start.rs') -Destination (Join-Path $target 'src/main.rs')
} finally {
    Pop-Location
}
Write-Output "Created $target"
Write-Output "Run cargo run --manifest-path `"$(Join-Path $target 'Cargo.toml')`""

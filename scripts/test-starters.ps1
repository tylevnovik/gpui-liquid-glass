# Build fresh consumer workspaces, including an adapted data-only example.
[CmdletBinding()]
param([switch] $Native, [string] $Destination)

$ErrorActionPreference = 'Stop'
$library = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
$generate = Join-Path $PSScriptRoot 'new-app.ps1'
if (-not $Destination) {
    $Destination = Join-Path $library ('target/starter checks/' + [guid]::NewGuid().ToString('N'))
}
$root = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Destination)
if (Test-Path -LiteralPath $root) { throw 'Pass a fresh test destination.' }
$null = [IO.Directory]::CreateDirectory($root)
$before = $env:CARGO_TARGET_DIR

function Assert-DeliveryRejected {
    param([string]$AppFolder, [string]$Cases, [string]$Reason)
    $path = Join-Path $AppFolder 'acceptance.json'
    $original = [IO.File]::ReadAllText($path)
    $utf8 = [Text.UTF8Encoding]::new($false)
    try {
        [IO.File]::WriteAllText($path, $Cases, $utf8)
        & (Join-Path $AppFolder 'check.ps1') -Delivery
    } catch {
        if (-not $_.Exception.Message.Contains($Reason)) { throw }
        Write-Host "Rejected as expected: $Reason"
        return
    } finally {
        [IO.File]::WriteAllText($path, $original, $utf8)
    }
    throw "Expected rejection: $Reason"
}

try {
    if (-not $before) { $env:CARGO_TARGET_DIR = Join-Path $library 'target' }
    foreach ($template in 'quick', 'workspace', 'settings', 'planner') {
        $app = Join-Path $root "$template sample"
        if ($template -eq 'quick') {
            & $generate $app -Name 'smoke-quick' -Chinese
        } else {
            & $generate $app -Name "smoke-$template" -Template $template -Chinese
        }
        if ($template -ne 'planner') {
            $module = if ($template -eq 'quick') { 'main.rs' } else { 'words.rs' }
            if (-not [IO.File]::ReadAllText((Join-Path $app "src/$module")).Contains('const CHINESE: bool = true;')) {
                throw "The generated $template must have Chinese controls."
            }
        }
        $refused = $false
        try {
            & $generate $app -Name 'should-not-overwrite'
        } catch {
            if ($_.Exception.Message -notlike '*already exists*') { throw }
            $refused = $true
        }
        if (-not $refused) { throw 'Generator accepted an existing directory.' }
        $guide = [IO.File]::ReadAllText((Join-Path $app 'AGENTS.md'))
        if ($guide -match '@[a-z]+@' -or -not $guide.Contains("smoke-$template")) {
            throw "Check generated instructions for $template"
        }
        Assert-DeliveryRejected $app '[]' 'No application cases'
        if ($template -eq 'workspace') {
            # Exercise replacement data with duplicate titles, a control-like ID,
            # long unbroken text, and a non-Latin row. Change no view or tests.
            $data = Join-Path $app 'src/content.rs'
            $source = [IO.File]::ReadAllText($data)
            # A consumer can replace the whole content module. It only owes
            # the host a TITLE and load() regardless of the UI language.
            $source = [regex]::Replace($source, 'pub const TITLE: [^;]*;', 'pub const TITLE: &str = "Reading list";')
            $source = $source.Replace('"inlet"', '"bookmark"')
            $source = $source.Replace('"The blue hour"', '"Before the ferry arrives"')
            $source = $source.Replace('"Lower flats"', '"' + ('LongPlace' * 15) + '"')
            # Keep the script ASCII-compatible with Windows PowerShell 5.1.
            $title = [regex]::Match($source, 'title: "([\u4e00-\u9fff]+)"').Groups[1].Value
            if (-not $title -or ([regex]::Matches($source, 'title: "Before the ferry arrives"')).Count -ne 2) {
                throw 'Update the adaptation fixture to exercise duplicate and Chinese titles.'
            }
            $source = $source.Replace($title, ($title * 12))
            [IO.File]::WriteAllText($data, $source, [Text.UTF8Encoding]::new($false))
            Assert-DeliveryRejected $app '[{"expect":"Show results","test":"model::tests::empty_then_single_row_and_multilingual_search","frame":"wide"}]' 'Only starter tests'
            Assert-DeliveryRejected $app '[{"expect":"Show results","test":"acceptance::new_case","frame":"../old"}]' 'PNG stem'
        }
        if ($template -eq 'planner') {
            $utf8 = [Text.UTF8Encoding]::new($false)
            # Compile the copyable test and cases directly from the playbook.
            $example = [IO.File]::ReadAllText((Join-Path $library 'docs/acceptance.md'))
            $test = [regex]::Match($example, '(?ms)^```rust\r?\n(.*?)\r?\n```').Groups[1].Value
            $cases = [regex]::Match($example, '(?ms)^```json\r?\n(.*?)\r?\n```').Groups[1].Value
            if (-not $test -or -not $cases) { throw 'Check the Rust and JSON examples in docs/acceptance.md.' }
            [IO.File]::WriteAllText((Join-Path $app 'src/acceptance.rs'), "$test`n", $utf8)
            Assert-DeliveryRejected $app '[{"expect":"Preview","test":"acceptance::never_ran","frame":"decision"}]' 'No passing test named'
            $ignored = $test.Replace('#[test]', "#[test]`n#[ignore]")
            try {
                [IO.File]::WriteAllText((Join-Path $app 'src/acceptance.rs'), "$ignored`n", $utf8)
                Assert-DeliveryRejected $app '[{"expect":"Preview","test":"acceptance::opening_session_survives_a_filter","frame":"decision"}]' 'No passing test named'
            } finally {
                [IO.File]::WriteAllText((Join-Path $app 'src/acceptance.rs'), "$test`n", $utf8)
            }
            [IO.File]::WriteAllText((Join-Path $app 'acceptance.json'), $cases, $utf8)
        }
        if ($template -eq 'planner' -and $Native) {
            & (Join-Path $app 'check.ps1') -Delivery
            $evidence = @(Get-ChildItem (Join-Path $app 'captures') -Recurse -File -Filter 'evidence.json')
            if ($evidence.Count -ne 1 -or ([IO.File]::ReadAllText($evidence[0].FullName) | ConvertFrom-Json).cases.Count -ne 2) {
                throw 'Expected two verified entries from this run.'
            }
            # A frame in an older capture directory cannot prove this run.
            $older = $evidence[0].DirectoryName
            Copy-Item -LiteralPath (Join-Path $older 'decision.png') -Destination (Join-Path $older 'obsolete.png')
            Assert-DeliveryRejected $app '[{"expect":"Preview","test":"acceptance::opening_session_survives_a_filter","frame":"obsolete"}]' 'Replay did not emit obsolete.png'
        } else {
            & (Join-Path $app 'check.ps1') -Native:$Native
        }
        if ($template -eq 'quick') {
            # Make sure a common packaging mistake really fails the check.
            $path = Join-Path $app 'Cargo.toml'
            $manifest = [IO.File]::ReadAllText($path)
            $bad = $manifest.Replace('[features]', "[features]`n" + 'default = ["capture"]')
            $refused = $false
            try {
                [IO.File]::WriteAllText($path, $bad, [Text.UTF8Encoding]::new($false))
                & (Join-Path $app 'check.ps1')
            } catch {
                if ($_.Exception.Message -notlike '*Remove capture from the default build*') { throw }
                $refused = $true
            } finally {
                [IO.File]::WriteAllText($path, $manifest, [Text.UTF8Encoding]::new($false))
            }
            if (-not $refused) { throw 'The default build included capture.' }
            Write-Host 'Caught capture enabled by default.'
        }
        Write-Host "Passed $template"
    }
} finally {
    $env:CARGO_TARGET_DIR = $before
}
Write-Host "Consumer checks in $root"

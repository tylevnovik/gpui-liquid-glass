[CmdletBinding()]
param(
    [string] $Output = 'captures/film',
    [string] $Encoder = 'ffmpeg',
    [switch] $Components
)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
$dest = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Output)
if (Test-Path -LiteralPath $dest) {
    throw 'Choose a new output folder. A previous image sequence might have extra frames.'
}
$ffmpeg = (Get-Command -Name $Encoder -CommandType Application -ErrorAction Stop).Source
$frames = Join-Path $dest 'frames'
Push-Location -LiteralPath $root
try {
    $mode = if ($Components) { '--component-film' } else { '--film' }
    cargo run --locked --release --features capture --bin glass-playground -- $mode $frames
    if ($LASTEXITCODE) { throw 'The native recording failed.' }

    $inputPattern = Join-Path $frames 'frame-%05d.png'
    $video = Join-Path $dest $(if ($Components) { 'components.mp4' } else { 'playground.mp4' })
    $loop = Join-Path $dest 'lens.webp'
    $filter = 'scale=iw:ih:out_color_matrix=bt709,format=yuv420p'
    & $ffmpeg -nostdin -hide_banner -loglevel error -n -framerate 60 -i $inputPattern -vf $filter -c:v libx264 -preset slow -crf 14 -pix_fmt yuv420p -colorspace bt709 -color_primaries bt709 -color_trc bt709 -an -movflags +faststart $video
    if ($LASTEXITCODE) { throw 'MP4 encoding failed.' }
    if ($Components) {
        Write-Output "Recorded $video"
        return
    }
    & $ffmpeg -nostdin -hide_banner -loglevel error -n -framerate 60 -t 3 -i $inputPattern -vf 'fps=30,scale=1024:-1:flags=lanczos' -c:v libwebp_anim -quality 92 -compression_level 5 -loop 0 $loop
    if ($LASTEXITCODE) { throw 'WebP encoding failed.' }
    Copy-Item -LiteralPath (Join-Path $frames 'frame-00000.png') -Destination (Join-Path $dest 'playground.png')
    Write-Output "Recorded $dest"
} finally {
    Pop-Location
}

param(
    [switch]$SkipBuild
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location -LiteralPath $root

$version = (Get-Content -LiteralPath (Join-Path $root 'VERSION') -Raw).Trim()
if ($version -notmatch '^v[1-9]\d*\.[0-9]$') {
    throw "VERSION must be v<major>.<minor> with one minor digit; got: $version"
}
$numericVersion = $version.Substring(1)

$manifestPath = Join-Path $root 'extension\chrome\manifest.json'
$manifest = Get-Content -LiteralPath $manifestPath -Raw | ConvertFrom-Json
if ($manifest.version -ne $numericVersion) {
    throw "Extension version $($manifest.version) does not match VERSION $version"
}

if (-not $SkipBuild) {
    cargo build --release --workspace
    if ($LASTEXITCODE -ne 0) { throw 'cargo build --release failed' }
}

$dist = Join-Path $root 'dist'
$stageName = "KOKATai-$version-windows-x64"
$stage = Join-Path $dist $stageName
if (Test-Path -LiteralPath $stage) { Remove-Item -LiteralPath $stage -Recurse -Force }
New-Item -ItemType Directory -Path $stage -Force | Out-Null
New-Item -ItemType Directory -Path (Join-Path $stage 'extension') -Force | Out-Null

foreach ($exe in @('kokatai.exe', 'kokataid.exe')) {
    $src = Join-Path $root "target\release\$exe"
    if (-not (Test-Path -LiteralPath $src)) { throw "Missing build output: $src" }
    Copy-Item -LiteralPath $src -Destination $stage
}
foreach ($file in @('README.md', 'CHANGELOG.md', 'LICENSE', 'VERSION')) {
    Copy-Item -LiteralPath (Join-Path $root $file) -Destination $stage
}
Copy-Item -LiteralPath (Join-Path $root 'extension\chrome') -Destination (Join-Path $stage 'extension\chrome') -Recurse
New-Item -ItemType Directory -Path (Join-Path $stage 'docs') -Force | Out-Null
Copy-Item -LiteralPath (Join-Path $root 'docs\DEVLOG.md') -Destination (Join-Path $stage 'docs\DEVLOG.md')
Copy-Item -LiteralPath (Join-Path $root 'docs\screenshot-v1.0.png') -Destination (Join-Path $stage 'docs\screenshot-v1.0.png')
Copy-Item -LiteralPath (Join-Path $root 'scripts\install.ps1') -Destination (Join-Path $stage 'install.ps1')

$zip = Join-Path $dist "$stageName.zip"
if (Test-Path -LiteralPath $zip) { Remove-Item -LiteralPath $zip -Force }
Compress-Archive -Path (Join-Path $stage '*') -DestinationPath $zip -CompressionLevel Optimal
$hash = Get-FileHash -LiteralPath $zip -Algorithm SHA256
$checksumPath = "$zip.sha256"
"$($hash.Hash.ToLowerInvariant())  $(Split-Path -Leaf $zip)" | Set-Content -LiteralPath $checksumPath -Encoding ascii

Write-Output "Package: $zip"
Write-Output "SHA256: $($hash.Hash.ToLowerInvariant())"

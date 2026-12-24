param(
    [switch]$SkipBuild
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location -LiteralPath $root

function Stop-Kokatai {
    $running = @(Get-Process -Name kokatai -ErrorAction SilentlyContinue)
    if ($running.Count -gt 0) {
        $exe = $null
        foreach ($p in $running) {
            if ($p.Path) { $exe = $p.Path; break }
        }
        if ($exe -and (Test-Path -LiteralPath $exe)) {
            # v1.2 and newer exit cleanly; older builds ignore --quit and are stopped below.
            Start-Process -FilePath $exe -ArgumentList '--quit' -WindowStyle Hidden -ErrorAction SilentlyContinue
            for ($i = 0; $i -lt 25; $i++) {
                Start-Sleep -Milliseconds 200
                if (-not (Get-Process -Name kokatai -ErrorAction SilentlyContinue)) { break }
            }
        }
        Get-Process -Name kokatai -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
        Start-Sleep -Milliseconds 400
    }
}

$version = (Get-Content -LiteralPath (Join-Path $root 'VERSION') -Raw).Trim()
if ($version -notmatch '^v[1-9]\d*\.[0-9]$') {
    throw "VERSION must be v<major>.<minor> with one minor digit; got: $version"
}
$numericVersion = $version.Substring(1)
$fullVersion = "$numericVersion.0"

$manifestPath = Join-Path $root 'extension\chrome\manifest.json'
$manifest = Get-Content -LiteralPath $manifestPath -Raw | ConvertFrom-Json
if ($manifest.version -ne $numericVersion) {
    throw "Extension version $($manifest.version) does not match VERSION $version"
}

$appPackage = Get-Content -LiteralPath (Join-Path $root 'app\package.json') -Raw | ConvertFrom-Json
if ($appPackage.version -ne $fullVersion) {
    throw "app/package.json version $($appPackage.version) does not match $fullVersion"
}
$tauriConf = Get-Content -LiteralPath (Join-Path $root 'app\src-tauri\tauri.conf.json') -Raw | ConvertFrom-Json
if ($tauriConf.version -ne $fullVersion) {
    throw "tauri.conf.json version $($tauriConf.version) does not match $fullVersion"
}
$workspaceToml = Get-Content -LiteralPath (Join-Path $root 'Cargo.toml') -Raw
if ($workspaceToml -notmatch '(?m)^\[workspace\.package\][\s\S]*?^version = "([^"]+)"') {
    throw 'Cannot read workspace.package.version from Cargo.toml'
}
if ($Matches[1] -ne $fullVersion) {
    throw "Cargo workspace version $($Matches[1]) does not match $fullVersion"
}

if (-not $SkipBuild) {
    Push-Location (Join-Path $root 'app')
    try {
        & npm.cmd ci --no-audit --no-fund
        if ($LASTEXITCODE -ne 0) { throw 'npm ci failed' }
        & npm.cmd run build
        if ($LASTEXITCODE -ne 0) { throw 'npm run build failed' }
    } finally {
        Pop-Location
    }

    $cargo = $null
    $cargoCmd = Get-Command cargo -ErrorAction SilentlyContinue
    if ($cargoCmd) {
        $cargo = $cargoCmd.Source
    } else {
        $candidate = Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe'
        if (Test-Path -LiteralPath $candidate) { $cargo = $candidate }
    }
    if (-not $cargo) { throw 'cargo not found; install Rust 1.85+ or add cargo to PATH' }

    # The running app locks target\release\kokatai.exe on Windows.
    Stop-Kokatai

    # custom-protocol embeds app\dist into the executable for a standalone release build.
    & $cargo build --release -p kokatai-app --features custom-protocol
    if ($LASTEXITCODE -ne 0) { throw 'cargo build --release failed' }
}

$dist = Join-Path $root 'dist'
$stageName = "KOKATai-$version-windows-x64"
$stage = Join-Path $dist $stageName
if (Test-Path -LiteralPath $stage) { Remove-Item -LiteralPath $stage -Recurse -Force }
New-Item -ItemType Directory -Path $stage -Force | Out-Null
New-Item -ItemType Directory -Path (Join-Path $stage 'extension') -Force | Out-Null

$exe = Join-Path $root 'target\release\kokatai.exe'
if (-not (Test-Path -LiteralPath $exe)) { throw "Missing build output: $exe" }
Copy-Item -LiteralPath $exe -Destination $stage

foreach ($file in @('README.md', 'CHANGELOG.md', 'LICENSE', 'VERSION')) {
    Copy-Item -LiteralPath (Join-Path $root $file) -Destination $stage
}
Copy-Item -LiteralPath (Join-Path $root 'extension\chrome') -Destination (Join-Path $stage 'extension\chrome') -Recurse
New-Item -ItemType Directory -Path (Join-Path $stage 'docs') -Force | Out-Null
Copy-Item -LiteralPath (Join-Path $root 'docs\DEVLOG.md') -Destination (Join-Path $stage 'docs\DEVLOG.md')
foreach ($doc in @('docs\research-v1.3.md', 'docs\overview-plan-v1.3.md', 'docs\plan-v1.4.md', 'docs\plan-v1.5.md')) {
    $docPath = Join-Path $root $doc
    if (-not (Test-Path -LiteralPath $docPath)) { throw "Missing documentation: $docPath" }
    Copy-Item -LiteralPath $docPath -Destination (Join-Path $stage 'docs') -Force
}
$designDoc = Get-ChildItem -LiteralPath $root -Filter 'KOKATai-*.md' -File | Select-Object -First 1
if (-not $designDoc) { throw 'Missing design record document: KOKATai-*.md' }
Copy-Item -LiteralPath $designDoc.FullName -Destination (Join-Path $stage $designDoc.Name)
$screenshot = Join-Path $root "docs\screenshot-$version.png"
if (-not (Test-Path -LiteralPath $screenshot)) { throw "Missing screenshot: $screenshot" }
Copy-Item -LiteralPath $screenshot -Destination (Join-Path $stage "docs\screenshot-$version.png")
Copy-Item -LiteralPath (Join-Path $root 'scripts\install.ps1') -Destination (Join-Path $stage 'install.ps1')

$zip = Join-Path $dist "$stageName.zip"
if (Test-Path -LiteralPath $zip) { Remove-Item -LiteralPath $zip -Force }
Compress-Archive -Path (Join-Path $stage '*') -DestinationPath $zip -CompressionLevel Optimal
$hash = Get-FileHash -LiteralPath $zip -Algorithm SHA256
$checksumPath = "$zip.sha256"
"$($hash.Hash.ToLowerInvariant())  $(Split-Path -Leaf $zip)" | Set-Content -LiteralPath $checksumPath -Encoding ascii

Write-Output "Package: $zip"
Write-Output "SHA256: $($hash.Hash.ToLowerInvariant())"

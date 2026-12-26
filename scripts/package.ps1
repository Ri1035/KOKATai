param(
    [switch]$SkipBuild
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$guideName = (-join ([char[]](0x6269, 0x5C55, 0x5B89, 0x88C5, 0x8BF4, 0x660E))) + '.md'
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

function Write-Checksum([string]$Path) {
    $hash = Get-FileHash -LiteralPath $Path -Algorithm SHA256
    $checksumPath = "$Path.sha256"
    "$($hash.Hash.ToLowerInvariant())  $(Split-Path -Leaf $Path)" | Set-Content -LiteralPath $checksumPath -Encoding ascii
    return $hash.Hash.ToLowerInvariant()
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
    $cargoCmd = Get-Command cargo -ErrorAction SilentlyContinue
    $cargoDir = if ($cargoCmd) { Split-Path -Parent $cargoCmd.Source } else { Join-Path $env:USERPROFILE '.cargo\bin' }
    if (-not (Test-Path -LiteralPath (Join-Path $cargoDir 'cargo.exe'))) {
        throw 'cargo not found; install Rust 1.85+ or add cargo to PATH'
    }
    $oldPath = $env:PATH
    $env:PATH = "$cargoDir;$env:PATH"

    Push-Location (Join-Path $root 'app')
    try {
        & npm.cmd ci --no-audit --no-fund
        if ($LASTEXITCODE -ne 0) { throw 'npm ci failed' }

        # The running app locks target\release\kokatai.exe on Windows.
        Stop-Kokatai

        # Tauri runs beforeBuildCommand (npm run build) and builds the exe + NSIS setup.
        & npm.cmd run tauri -- build --bundles nsis
        if ($LASTEXITCODE -ne 0) { throw 'tauri build --bundles nsis failed' }
    } finally {
        Pop-Location
        $env:PATH = $oldPath
    }
}

$dist = Join-Path $root 'dist'
if (-not (Test-Path -LiteralPath $dist)) { New-Item -ItemType Directory -Path $dist -Force | Out-Null }

$stageName = "KOKATai-$version-windows-x64"
$stage = Join-Path $dist $stageName
if (Test-Path -LiteralPath $stage) { Remove-Item -LiteralPath $stage -Recurse -Force }
New-Item -ItemType Directory -Path $stage -Force | Out-Null
New-Item -ItemType Directory -Path (Join-Path $stage 'extension') -Force | Out-Null

$exe = Join-Path $root 'target\release\kokatai.exe'
if (-not (Test-Path -LiteralPath $exe)) { throw "Missing build output: $exe" }
Copy-Item -LiteralPath $exe -Destination $stage

foreach ($file in @('README.md', 'CHANGELOG.md', 'LICENSE', 'VERSION', $guideName)) {
    $item = Join-Path $root $file
    if (-not (Test-Path -LiteralPath $item)) { throw "Missing file: $item" }
    Copy-Item -LiteralPath $item -Destination $stage
}
Copy-Item -LiteralPath (Join-Path $root 'extension\chrome') -Destination (Join-Path $stage 'extension\chrome') -Recurse
New-Item -ItemType Directory -Path (Join-Path $stage 'docs') -Force | Out-Null
Copy-Item -LiteralPath (Join-Path $root 'docs\DEVLOG.md') -Destination (Join-Path $stage 'docs\DEVLOG.md')
foreach ($doc in @('docs\research-v1.3.md', 'docs\overview-plan-v1.3.md', 'docs\plan-v1.4.md', 'docs\plan-v1.5.md', 'docs\plan-v1.6.md', 'docs\plan-v1.7.md', 'docs\plan-v1.8.md', 'docs\plan-v1.9.md', 'docs\plan-v2.0.md', 'docs\plan-v2.1.md', 'docs\plan-v2.2.md')) {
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
$screenshotDark = Join-Path $root "docs\screenshot-$version-dark.png"
if (Test-Path -LiteralPath $screenshotDark) {
    Copy-Item -LiteralPath $screenshotDark -Destination (Join-Path $stage "docs\screenshot-$version-dark.png")
}
Copy-Item -LiteralPath (Join-Path $root 'scripts\install.ps1') -Destination (Join-Path $stage 'install.ps1')

# Portable/manual ZIP (existing install.ps1 workflow).
$zip = Join-Path $dist "$stageName.zip"
if (Test-Path -LiteralPath $zip) { Remove-Item -LiteralPath $zip -Force }
Compress-Archive -Path (Join-Path $stage '*') -DestinationPath $zip -CompressionLevel Optimal
$zipHash = Write-Checksum $zip

# Standalone browser extension package.
$extStageName = "KOKATai-extension-$version"
$extStage = Join-Path $dist $extStageName
if (Test-Path -LiteralPath $extStage) { Remove-Item -LiteralPath $extStage -Recurse -Force }
New-Item -ItemType Directory -Path $extStage -Force | Out-Null
Copy-Item -LiteralPath (Join-Path $root 'extension\chrome') -Destination (Join-Path $extStage 'chrome') -Recurse
Copy-Item -LiteralPath (Join-Path $root $guideName) -Destination (Join-Path $extStage $guideName)
$extZip = Join-Path $dist "$extStageName.zip"
if (Test-Path -LiteralPath $extZip) { Remove-Item -LiteralPath $extZip -Force }
Compress-Archive -Path (Join-Path $extStage '*') -DestinationPath $extZip -CompressionLevel Optimal
$extHash = Write-Checksum $extZip

# NSIS one-click installer produced by Tauri.
$nsisDir = Join-Path $root 'target\release\bundle\nsis'
if (-not (Test-Path -LiteralPath $nsisDir)) { throw "Missing NSIS output folder: $nsisDir" }
$setup = Get-ChildItem -LiteralPath $nsisDir -Filter "*$fullVersion*setup.exe" -File | Sort-Object LastWriteTime -Descending | Select-Object -First 1
if (-not $setup) {
    $setup = Get-ChildItem -LiteralPath $nsisDir -Filter '*setup.exe' -File | Sort-Object LastWriteTime -Descending | Select-Object -First 1
}
if (-not $setup) { throw "Missing NSIS setup executable in $nsisDir" }
$setupOut = Join-Path $dist "KOKATai-$version-windows-x64-setup.exe"
if (Test-Path -LiteralPath $setupOut) { Remove-Item -LiteralPath $setupOut -Force }
Copy-Item -LiteralPath $setup.FullName -Destination $setupOut -Force
$setupHash = Write-Checksum $setupOut

$verify = Join-Path $root 'scripts\verify.ps1'
& $verify -Artifacts -SkipBuild -SkipTests

Write-Output "Portable package: $zip"
Write-Output "Portable SHA256: $zipHash"
Write-Output "Extension package: $extZip"
Write-Output "Extension SHA256: $extHash"
Write-Output "NSIS installer: $setupOut"
Write-Output "NSIS SHA256: $setupHash"

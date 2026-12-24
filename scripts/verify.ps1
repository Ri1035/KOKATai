param(
    [switch]$Artifacts,
    [switch]$SkipBuild,
    [switch]$SkipTests
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location -LiteralPath $root
$guideName = (-join ([char[]](0x6269, 0x5C55, 0x5B89, 0x88C5, 0x8BF4, 0x660E))) + '.md'

function Read-Utf8Text([string]$Path) {
    return [System.IO.File]::ReadAllText($Path, [System.Text.Encoding]::UTF8)
}

function Get-Sha256Hex([string]$Path) {
    return (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant()
}

function Get-EntryText($Entry) {
    $reader = New-Object System.IO.StreamReader($Entry.Open(), [System.Text.Encoding]::UTF8)
    try { return $reader.ReadToEnd() } finally { $reader.Dispose() }
}

function Get-EntrySha256($Entry) {
    $sha = [System.Security.Cryptography.SHA256]::Create()
    $stream = $Entry.Open()
    try {
        $bytes = $sha.ComputeHash($stream)
        return ([BitConverter]::ToString($bytes) -replace '-', '').ToLowerInvariant()
    } finally {
        $stream.Dispose()
        $sha.Dispose()
    }
}

function Assert-ZipEntries($Zip, [string[]]$Required) {
    $map = @{}
    foreach ($entry in $Zip.Entries) {
        $name = ($entry.FullName -replace '\\', '/')
        if ($name.EndsWith('/')) { continue }
        $map[$name] = $entry
    }
    foreach ($item in $Required) {
        if (-not $map.ContainsKey($item)) {
            throw "ZIP is missing required entry: $item"
        }
    }
    return $map
}

# ---------------------------------------------------------------------------
# Version consistency
# ---------------------------------------------------------------------------
$version = (Read-Utf8Text (Join-Path $root 'VERSION')).Trim()
if ($version -notmatch '^v[1-9]\d*\.[0-9]$') {
    throw "VERSION must be v<major>.<minor> with one minor digit; got: $version"
}
$numericVersion = $version.Substring(1)
$fullVersion = "$numericVersion.0"

$appPackage = (Read-Utf8Text (Join-Path $root 'app\package.json')) | ConvertFrom-Json
if ($appPackage.version -ne $fullVersion) {
    throw "app/package.json version $($appPackage.version) does not match $fullVersion"
}

# PowerShell 5.1 ConvertFrom-Json rejects the empty-string root key in package-lock.json.
$lockText = Read-Utf8Text (Join-Path $root 'app\package-lock.json')
if ($lockText -notmatch '(?s)^\s*\{\s*"name":\s*"kokatai-app",\s*"version":\s*"([^"]+)"') {
    throw 'Cannot read top-level version from app/package-lock.json'
}
if ($Matches[1] -ne $fullVersion) {
    throw "app/package-lock.json version $($Matches[1]) does not match $fullVersion"
}
if ($lockText -notmatch '(?s)"packages":\s*\{\s*"":\s*\{\s*"name":\s*"kokatai-app",\s*"version":\s*"([^"]+)"') {
    throw 'Cannot read root package version from app/package-lock.json'
}
if ($Matches[1] -ne $fullVersion) {
    throw "app/package-lock.json root version $($Matches[1]) does not match $fullVersion"
}

$tauriConf = (Read-Utf8Text (Join-Path $root 'app\src-tauri\tauri.conf.json')) | ConvertFrom-Json
if ($tauriConf.version -ne $fullVersion) {
    throw "tauri.conf.json version $($tauriConf.version) does not match $fullVersion"
}

$manifest = (Read-Utf8Text (Join-Path $root 'extension\chrome\manifest.json')) | ConvertFrom-Json
if ($manifest.version -ne $numericVersion) {
    throw "Extension version $($manifest.version) does not match VERSION $version"
}

$workspaceToml = Read-Utf8Text (Join-Path $root 'Cargo.toml')
if ($workspaceToml -notmatch '(?m)^\[workspace\.package\][\s\S]*?^version = "([^"]+)"') {
    throw 'Cannot read workspace.package.version from Cargo.toml'
}
if ($Matches[1] -ne $fullVersion) {
    throw "Cargo workspace version $($Matches[1]) does not match $fullVersion"
}
Write-Output "[verify] versions OK: $version / $fullVersion / extension $numericVersion"

# ---------------------------------------------------------------------------
# Locale key and placeholder parity
# ---------------------------------------------------------------------------
$zh = (Read-Utf8Text (Join-Path $root 'app\locales\zh-CN.json')) | ConvertFrom-Json
$en = (Read-Utf8Text (Join-Path $root 'app\locales\en.json')) | ConvertFrom-Json
$zhKeys = @($zh.PSObject.Properties.Name)
$enKeys = @($en.PSObject.Properties.Name)
$pluralSuffix = '_(zero|one|two|few|many|other)$'
$zhMap = @{}
$enMap = @{}
foreach ($property in $zh.PSObject.Properties) {
    $base = $property.Name -replace $pluralSuffix, ''
    if (-not $zhMap.ContainsKey($base)) { $zhMap[$base] = New-Object System.Collections.ArrayList }
    [void]$zhMap[$base].Add($property.Value)
}
foreach ($property in $en.PSObject.Properties) {
    $base = $property.Name -replace $pluralSuffix, ''
    if (-not $enMap.ContainsKey($base)) { $enMap[$base] = New-Object System.Collections.ArrayList }
    [void]$enMap[$base].Add($property.Value)
}
$missingEn = @($zhMap.Keys | Where-Object { -not $enMap.ContainsKey($_) })
$missingZh = @($enMap.Keys | Where-Object { -not $zhMap.ContainsKey($_) })
if ($missingEn.Count -gt 0) { throw "Logical keys missing in en.json: $($missingEn -join ', ')" }
if ($missingZh.Count -gt 0) { throw "Logical keys missing in zh-CN.json: $($missingZh -join ', ')" }
$localeFiles = @{ 'zh-CN.json' = $zh; 'en.json' = $en }
foreach ($localeFile in $localeFiles.Keys) {
    foreach ($property in $localeFiles[$localeFile].PSObject.Properties) {
        $value = [string]$property.Value
        if ([string]::IsNullOrWhiteSpace($value)) {
            throw "Empty locale value: $localeFile $($property.Name)"
        }
        if (([regex]::Matches($value, '\{').Count) -ne ([regex]::Matches($value, '\}').Count)) {
            throw "Unbalanced braces in $localeFile $($property.Name)"
        }
        foreach ($match in [regex]::Matches($value, '\{[^{}]*\}')) {
            if ($match.Value -notmatch '^\{[A-Za-z0-9_]+\}$' -and $match.Value -notmatch '^\{\s*\}$') {
                throw "Malformed placeholder in $localeFile $($property.Name): $($match.Value)"
            }
        }
    }
}
Write-Output "[verify] locale parity OK: $($zhMap.Count) logical keys ($($zhKeys.Count) zh / $($enKeys.Count) en entries); placeholders balanced"

# ---------------------------------------------------------------------------
# Build and tests
# ---------------------------------------------------------------------------
if (-not $SkipBuild) {
    Push-Location (Join-Path $root 'app')
    try {
        & npm.cmd run build
        if ($LASTEXITCODE -ne 0) { throw 'npm run build failed' }
    } finally {
        Pop-Location
    }
    Write-Output '[verify] frontend build OK'
}

if (-not $SkipTests) {
    $cargoCmd = Get-Command cargo -ErrorAction SilentlyContinue
    $cargoDir = if ($cargoCmd) { Split-Path -Parent $cargoCmd.Source } else { Join-Path $env:USERPROFILE '.cargo\bin' }
    $cargoExe = Join-Path $cargoDir 'cargo.exe'
    if (-not (Test-Path -LiteralPath $cargoExe)) { throw 'cargo not found; install Rust 1.85+ or add cargo to PATH' }
    $oldPath = $env:PATH
    $env:PATH = "$cargoDir;$env:PATH"
    try {
        & $cargoExe test --workspace
        if ($LASTEXITCODE -ne 0) { throw 'cargo test --workspace failed' }
    } finally {
        $env:PATH = $oldPath
    }
    Write-Output '[verify] cargo tests OK'

    $nodeCmd = Get-Command node -ErrorAction SilentlyContinue
    if (-not $nodeCmd) { throw 'node not found' }
    & $nodeCmd.Source --test 'extension\tests\service-worker.test.mjs'
    if ($LASTEXITCODE -ne 0) { throw 'extension tests failed' }
    Write-Output '[verify] extension tests OK'
}

# ---------------------------------------------------------------------------
# Release artifacts
# ---------------------------------------------------------------------------
if ($Artifacts) {
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $dist = Join-Path $root 'dist'
    $portable = Join-Path $dist "KOKATai-$version-windows-x64.zip"
    $extZip = Join-Path $dist "KOKATai-extension-$version.zip"
    $setup = Join-Path $dist "KOKATai-$version-windows-x64-setup.exe"
    $targetExe = Join-Path $root 'target\release\kokatai.exe'

    foreach ($artifact in @($portable, $extZip, $setup)) {
        if (-not (Test-Path -LiteralPath $artifact)) { throw "Missing artifact: $artifact" }
        $checksumPath = "$artifact.sha256"
        if (-not (Test-Path -LiteralPath $checksumPath)) { throw "Missing checksum file: $checksumPath" }
        $parts = ((Read-Utf8Text $checksumPath).Trim()) -split '\s+'
        if ($parts.Count -lt 2) { throw "Invalid checksum format: $checksumPath" }
        $actual = Get-Sha256Hex $artifact
        if ($parts[0].ToLowerInvariant() -ne $actual) { throw "SHA-256 mismatch for $(Split-Path -Leaf $artifact)" }
        if ($parts[1] -ne (Split-Path -Leaf $artifact)) { throw "Checksum filename mismatch for $(Split-Path -Leaf $artifact)" }
        Write-Output "[verify] checksum OK: $(Split-Path -Leaf $artifact) $actual"
    }

    if (-not (Test-Path -LiteralPath $targetExe)) { throw "Missing build output: $targetExe" }
    $exeInfo = (Get-Item -LiteralPath $targetExe).VersionInfo
    $fileVersion = $exeInfo.FileVersion.Trim()
    $productVersion = $exeInfo.ProductVersion.Trim()
    $versionPattern = '^' + [regex]::Escape($fullVersion) + '(\.0)?$'
    if ($fileVersion -notmatch $versionPattern -or $productVersion -notmatch $versionPattern) {
        throw "Build exe metadata mismatch: FileVersion=[$fileVersion] ProductVersion=[$productVersion], expected $fullVersion"
    }
    $targetHash = Get-Sha256Hex $targetExe
    Write-Output "[verify] build exe metadata OK: $productVersion"

    $zip = [System.IO.Compression.ZipFile]::OpenRead($portable)
    try {
        $required = @(
            'kokatai.exe', 'README.md', 'CHANGELOG.md', 'LICENSE', 'VERSION', $guideName,
            'extension/chrome/manifest.json', 'extension/chrome/service-worker.js',
            'docs/DEVLOG.md', "docs/plan-$version.md", "docs/screenshot-$version.png", 'install.ps1'
        )
        $map = Assert-ZipEntries $zip $required
        $designEntries = @($map.Keys | Where-Object { $_ -match '^KOKATai-[^/]+\.md$' })
        if ($designEntries.Count -lt 1) { throw 'Portable ZIP is missing the design record document' }
        if ((Get-EntryText $map['VERSION']).Trim() -ne $version) { throw 'Portable ZIP VERSION does not match' }
        $portableManifest = (Get-EntryText $map['extension/chrome/manifest.json']) | ConvertFrom-Json
        if ($portableManifest.version -ne $numericVersion) { throw 'Portable ZIP extension version does not match' }
        $portableExeHash = Get-EntrySha256 $map['kokatai.exe']
        if ($portableExeHash -ne $targetHash) { throw 'Portable ZIP exe does not match target/release/kokatai.exe' }
        Write-Output "[verify] portable zip OK: $($map.Count) files, exe matches build output"
    } finally {
        $zip.Dispose()
    }

    $zip = [System.IO.Compression.ZipFile]::OpenRead($extZip)
    try {
        $required = @('chrome/manifest.json', 'chrome/service-worker.js', $guideName)
        $map = Assert-ZipEntries $zip $required
        $extManifest = (Get-EntryText $map['chrome/manifest.json']) | ConvertFrom-Json
        if ($extManifest.version -ne $numericVersion) { throw 'Extension ZIP manifest version does not match' }
        Write-Output "[verify] extension zip OK: version $numericVersion"
    } finally {
        $zip.Dispose()
    }

    Write-Output "[verify] artifacts OK: $version"
}
Write-Output '[verify] ALL CHECKS PASSED'

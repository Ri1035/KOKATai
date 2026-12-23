param(
    [string]$Source,
    [string]$InstallDir = (Join-Path $env:LOCALAPPDATA 'Programs\KOKATai'),
    [switch]$NoStartup,
    [switch]$NoStart
)

$ErrorActionPreference = 'Stop'

if (-not $Source) {
    if (Test-Path -LiteralPath (Join-Path $PSScriptRoot 'kokatai.exe')) {
        $Source = $PSScriptRoot
    } else {
        $Source = Split-Path -Parent $PSScriptRoot
    }
}
$Source = (Resolve-Path -LiteralPath $Source).Path
$InstallDir = [System.IO.Path]::GetFullPath($InstallDir)

$sourceExe = Join-Path $Source 'kokatai.exe'
if (-not (Test-Path -LiteralPath $sourceExe)) {
    throw "Missing file: kokatai.exe (source: $Source)"
}

# Stop the app and any KOKATai 1.0 background service before replacing files.
Get-Process -Name kokatai, kokataid -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep -Milliseconds 1000

New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null

if ($Source.TrimEnd('\') -ne $InstallDir.TrimEnd('\')) {
    foreach ($name in @('kokatai.exe', 'README.md', 'CHANGELOG.md', 'LICENSE', 'VERSION', 'install.ps1')) {
        $item = Join-Path $Source $name
        if (Test-Path -LiteralPath $item) {
            Copy-Item -LiteralPath $item -Destination $InstallDir -Force
        }
    }
    foreach ($dir in @('docs', 'extension')) {
        $from = Join-Path $Source $dir
        $to = Join-Path $InstallDir $dir
        if (Test-Path -LiteralPath $from) {
            if (Test-Path -LiteralPath $to) { Remove-Item -LiteralPath $to -Recurse -Force }
            Copy-Item -LiteralPath $from -Destination $to -Recurse -Force
        }
    }
}

# KOKATai 1.1 is a single executable; the old background daemon is no longer used.
$oldDaemon = Join-Path $InstallDir 'kokataid.exe'
if (Test-Path -LiteralPath $oldDaemon) {
    Remove-Item -LiteralPath $oldDaemon -Force
}

$dataRoot = Join-Path $env:LOCALAPPDATA 'KOKATai'
$configPath = Join-Path $dataRoot 'Data\AppConfig.json'
$runKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
$installedExe = Join-Path $InstallDir 'kokatai.exe'

if ($NoStartup) {
    # Do not leave an old v1.0 daemon autostart entry behind.
    if (Test-Path -LiteralPath $runKey) {
        Remove-ItemProperty -Path $runKey -Name 'KOKATai' -ErrorAction SilentlyContinue
    }
    Write-Output 'Startup not registered (-NoStartup).'
} else {
    # A fresh install starts with the app's own startup setting enabled.
    # Existing AppConfig.json files are left untouched.
    if (-not (Test-Path -LiteralPath $configPath)) {
        $dataDir = Split-Path -Parent $configPath
        New-Item -ItemType Directory -Path $dataDir -Force | Out-Null
        Set-Content -LiteralPath $configPath -Value '{"General":{"IsStartatboot":true}}' -Encoding ASCII
    }
    if (-not (Test-Path -LiteralPath $runKey)) {
        New-Item -Path $runKey -Force | Out-Null
    }
    $startupCommand = '"' + $installedExe + '" --selfStart'
    Set-ItemProperty -Path $runKey -Name 'KOKATai' -Value $startupCommand -Type String
    Write-Output "Startup registered: $installedExe --selfStart"
}

if (-not $NoStart) {
    Start-Process -FilePath $installedExe -WorkingDirectory $InstallDir
    Write-Output "Started: $installedExe"
}

Write-Output "Install dir: $InstallDir"
Write-Output "Data dir: $dataRoot"
Write-Output 'Load extension\chrome as an unpacked extension in Chrome/Edge to collect website time.'

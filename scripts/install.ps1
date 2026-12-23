param(
    [string]$Source,
    [string]$InstallDir = (Join-Path $env:LOCALAPPDATA 'Programs\KOKATai'),
    [switch]$NoStartup,
    [switch]$NoStart
)

$ErrorActionPreference = 'Stop'

if (-not $Source) {
    if (Test-Path -LiteralPath (Join-Path $PSScriptRoot 'kokataid.exe')) {
        $Source = $PSScriptRoot
    } else {
        $Source = Split-Path -Parent $PSScriptRoot
    }
}
$Source = (Resolve-Path -LiteralPath $Source).Path
$InstallDir = [System.IO.Path]::GetFullPath($InstallDir)

foreach ($exe in @('kokatai.exe', 'kokataid.exe')) {
    if (-not (Test-Path -LiteralPath (Join-Path $Source $exe))) {
        throw "Missing file: $exe (source: $Source)"
    }
}

New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null

if ($Source.TrimEnd('\') -ne $InstallDir.TrimEnd('\')) {
    Get-Process -Name kokatai, kokataid -ErrorAction SilentlyContinue | Stop-Process -Force
    Start-Sleep -Milliseconds 800

    foreach ($name in @('kokatai.exe', 'kokataid.exe', 'README.md', 'CHANGELOG.md', 'LICENSE', 'VERSION', 'install.ps1')) {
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

if (-not $NoStartup) {
    $runKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
    if (-not (Test-Path -LiteralPath $runKey)) {
        New-Item -Path $runKey -Force | Out-Null
    }
    $daemon = Join-Path $InstallDir 'kokataid.exe'
    Set-ItemProperty -Path $runKey -Name 'KOKATai' -Value ('"' + $daemon + '"') -Type String
    Write-Output "Startup registered: $daemon"
}

if (-not $NoStart) {
    $daemon = Join-Path $InstallDir 'kokataid.exe'
    Start-Process -FilePath $daemon -WorkingDirectory $InstallDir
    Write-Output "Daemon started: $daemon"
}

Write-Output "Install dir: $InstallDir"
Write-Output "Data dir: $(Join-Path $env:LOCALAPPDATA 'KOKATai')"
Write-Output 'Open kokatai.exe to view statistics. Load extension\chrome as an unpacked extension in Chrome/Edge.'

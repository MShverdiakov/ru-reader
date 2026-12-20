$ErrorActionPreference = "Stop"

$mingw = $null
$winget = "$env:LOCALAPPDATA\Microsoft\WinGet\Packages"
if (Test-Path $winget) {
    $mingw = Get-ChildItem $winget -Directory |
        Where-Object { $_.Name -like "BrechtSanders.WinLibs*" } |
        ForEach-Object { Join-Path $_.FullName "mingw64\bin" } |
        Where-Object { Test-Path (Join-Path $_ "dlltool.exe") } |
        Select-Object -First 1
}
if (-not $mingw -and (Get-Command dlltool.exe -ErrorAction SilentlyContinue)) {
    $mingw = Split-Path (Get-Command dlltool.exe).Source
}
if (-not $mingw) {
    throw "MinGW (dlltool.exe) not found. Install WinLibs: winget install BrechtSanders.WinLibs.POSIX.UCRT"
}

$env:Path = "$env:USERPROFILE\.cargo\bin;$mingw;$env:Path"
Push-Location $PSScriptRoot
try {
    cargo build --release -p ru-reader-server
    if ($LASTEXITCODE -ne 0) {
        throw "cargo build failed with exit code $LASTEXITCODE"
    }
} finally {
    Pop-Location
}

$binary = Join-Path $PSScriptRoot "target\release\ru-reader-server.exe"
Write-Host ""
Write-Host "binary: $binary"
Write-Host "run:    $binary --no-hotkey"

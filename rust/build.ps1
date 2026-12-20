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

if ($PSScriptRoot -match '[^\x20-\x7E]') {
    throw "project path has non-ASCII characters ($PSScriptRoot) and the GNU linker cannot build there; move the repository to a path with ASCII letters only, for example C:\ru-reader"
}

$cargoBin = if ($env:CARGO_HOME) { Join-Path $env:CARGO_HOME "bin" } else { Join-Path $env:USERPROFILE ".cargo\bin" }
$env:Path = "$cargoBin;$mingw;$env:Path"
$sysroot = (& rustc --print sysroot 2>&1 | Out-String).Trim()
if ($sysroot -match '[^\x20-\x7E]') {
    throw "Rust toolchain folder has non-ASCII characters ($sysroot) and the GNU linker cannot build with it; set RUSTUP_HOME and CARGO_HOME to ASCII paths such as C:\rustup and C:\cargo, then install the toolchain there"
}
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

$ErrorActionPreference = "Stop"

if ($PSScriptRoot -match '[^\x20-\x7E]') {
    throw "project path has non-ASCII characters ($PSScriptRoot) and the GNU linker cannot build there; move the repository to a path with ASCII letters only, for example C:\ru-reader"
}

$cargoDir = if ($env:CARGO_HOME) { Join-Path $env:CARGO_HOME "bin" } else { Join-Path $env:USERPROFILE ".cargo\bin" }
$mingw = Get-ChildItem (Join-Path $env:LOCALAPPDATA "Microsoft\WinGet\Packages") `
    -Directory -Filter "BrechtSanders.WinLibs*" -ErrorAction SilentlyContinue |
    ForEach-Object { Join-Path $_.FullName "mingw64\bin" } |
    Where-Object { Test-Path (Join-Path $_ "gcc.exe") } |
    Select-Object -First 1

$parts = @($cargoDir)
if ($mingw) { $parts += $mingw }
$env:Path = ($parts -join ";") + ";" + $env:Path

Set-Location $PSScriptRoot
& cargo run --release -- @args
exit $LASTEXITCODE

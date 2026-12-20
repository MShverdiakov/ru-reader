$ErrorActionPreference = "Stop"

$cargoDir = Join-Path $env:USERPROFILE ".cargo\bin"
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

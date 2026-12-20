param([switch]$Remove)

$key = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run"
$name = "ru-reader"

if ($Remove) {
    Remove-ItemProperty -Path $key -Name $name -ErrorAction SilentlyContinue
    Write-Host "autostart removed"
    return
}

$exe = Join-Path $PSScriptRoot "target\release\ru-reader-server.exe"
if (-not (Test-Path $exe)) {
    throw "binary not found: $exe (run build.ps1 first)"
}
Set-ItemProperty -Path $key -Name $name -Value "`"$exe`""
Write-Host "autostart: $exe"

param(
    [string]$Exe = "$PSScriptRoot\target\release\ru-reader-server.exe",
    [int]$Port = 43129
)

$ErrorActionPreference = "Stop"
if (-not (Test-Path $Exe)) {
    throw "server binary not found: $Exe (run cargo build --release -p ru-reader-server)"
}

$log = Join-Path $env:TEMP "ru-reader-smoke.log"
if (Test-Path $log) { Remove-Item $log -Force }
$process = Start-Process -FilePath $Exe -ArgumentList "--no-hotkey", "--port", $Port `
    -RedirectStandardError $log -PassThru -WindowStyle Hidden

function Get-Health {
    Invoke-RestMethod -Method Get -Uri "http://127.0.0.1:$Port/health" -TimeoutSec 5
}

try {
    Write-Host "waiting for the service..."
    $ready = $false
    for ($i = 0; $i -lt 120; $i++) {
        Start-Sleep -Milliseconds 500
        try {
            $health = Get-Health
        } catch {
            continue
        }
        if ($health.loaded -and $health.status -eq "готово") {
            $ready = $true
            break
        }
    }
    if (-not $ready) {
        throw "service did not become ready in 60 s (see $log)"
    }
    Write-Host "ready: voice=$($health.voice) hotkey=$($health.hotkey)"

    $voices = Invoke-RestMethod -Uri "http://127.0.0.1:$Port/voices"
    Write-Host "voices: $($voices.voices.Count)"

    $body = @{ text = "Проверка сервиса: короткая фраза для дымового теста." } |
        ConvertTo-Json -Compress
    $bytes = [System.Text.Encoding]::UTF8.GetBytes($body)
    Invoke-RestMethod -Method Post -Uri "http://127.0.0.1:$Port/speak" `
        -Body $bytes -ContentType "application/json; charset=utf-8" | Out-Null

    $finished = $false
    for ($i = 0; $i -lt 240; $i++) {
        Start-Sleep -Milliseconds 250
        $health = Get-Health
        if ((-not $health.busy) -and (-not $health.playing) -and $health.progress.done -gt 0) {
            $finished = $true
            break
        }
    }
    if (-not $finished) { throw "speech did not finish in 60 s" }
    Write-Host ("speech: {0}/{1} runs, RTF {2:N2}" -f `
        $health.progress.done, $health.progress.total, $health.rtf)

    if ($health.error) { throw "service error: $($health.error)" }
    Write-Host "PASS"
}
finally {
    try {
        Invoke-RestMethod -Method Post -Uri "http://127.0.0.1:$Port/shutdown" -TimeoutSec 3 | Out-Null
    } catch { }
    Start-Sleep -Milliseconds 500
    if (-not $process.HasExited) { Stop-Process -Id $process.Id -Force }
    if (Test-Path $log) { Remove-Item $log -Force -ErrorAction SilentlyContinue }
}

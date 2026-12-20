$ErrorActionPreference = "Stop"

$ModelDir = Join-Path $env:LOCALAPPDATA "ru-reader\models\qwen-gguf"
New-Item -ItemType Directory -Force -Path $ModelDir | Out-Null

$EngineRev = "engine-0.2.2"
$QwenRev = "b7ee2e8c7459c3bea99da23e3d178125a7d1713c"
$LoraRev = "c16b3af3db3095120efc1ebb73f6522442bcb3b1"

$Files = @(
    @{ Url = "https://github.com/timoncool/qwentts.cpp/releases/download/$EngineRev/qwen-windows-x64.zip"; Path = "engine\_engine.zip"; Size = 3565914; Sha = "2ed5d533f3a55ddefd694c28bcb9ffb752ce69986eaa97b0ed78a4735ff9f719"; Zip = $true },
    @{ Url = "https://github.com/timoncool/qwentts.cpp/releases/download/$EngineRev/ggml-cuda12-windows-x64.dll"; Path = "engine\ggml-cuda.dll"; Size = 170425344; Sha = "c3f90817bdf1ae6ec5c8b83a0721981acec2a9c7332d92cee92fc8200c6de0bc"; Zip = $false },
    @{ Url = "https://huggingface.co/Serveurperso/Qwen3-TTS-GGUF/resolve/$QwenRev/qwen-tokenizer-12hz-Q8_0.gguf"; Path = "qwen-tokenizer-12hz-Q8_0.gguf"; Size = 291150624; Sha = "1883beeed99348fc35e23dd225e9082f93f6f8c109330a33d935baa8acdbfd94"; Zip = $false },
    @{ Url = "https://huggingface.co/Serveurperso/Qwen3-TTS-GGUF/resolve/$QwenRev/qwen-talker-1.7b-base-Q8_0.gguf"; Path = "qwen-talker-1.7b-base-Q8_0.gguf"; Size = 2079448256; Sha = "4b9a33a236908dd9435a42f7a396e38038329d053b704342a6413c08544c4fda"; Zip = $false },
    @{ Url = "https://huggingface.co/siriusfreak/qwen3-tts-12hz-1.7b-ru-stress-cf/resolve/$LoraRev/lora/adapter.safetensors"; Path = "ru-stress-lora.safetensors"; Size = 34908456; Sha = "88a94c0fbe85800d309f94bb9c28d698bf9c86d9494617b6cf4dd996cc13648b"; Zip = $false }
)

function Get-Sha256([string]$Path) {
    (Get-FileHash -Algorithm SHA256 -Path $Path).Hash.ToLowerInvariant()
}

foreach ($item in $Files) {
    $target = Join-Path $ModelDir $item.Path
    $parent = Split-Path $target -Parent
    New-Item -ItemType Directory -Force -Path $parent | Out-Null
    if ((Test-Path $target) -and ((Get-Item $target).Length -eq $item.Size) -and ((Get-Sha256 $target) -eq $item.Sha)) {
        Write-Host "$($item.Path): already present"
        if ($item.Zip -and -not (Test-Path (Join-Path $parent "qwen.dll"))) {
            Expand-Archive -Path $target -DestinationPath $parent -Force
        }
        continue
    }
    Write-Host "$($item.Path): $([math]::Round($item.Size / 1MB)) MB"
    & curl.exe -L --fail --retry 5 --retry-delay 3 -o $target $item.Url
    if ($LASTEXITCODE -ne 0) { throw "download failed: $($item.Url)" }
    if ((Get-Sha256 $target) -ne $item.Sha) {
        Remove-Item $target -Force
        throw "SHA-256 mismatch: $($item.Path)"
    }
    if ($item.Zip) {
        Expand-Archive -Path $target -DestinationPath $parent -Force
    }
}

$versions = @{
    "nvidia-cublas-cu12" = "12.9.2.10";
    "nvidia-cuda-runtime-cu12" = "12.9.79"
}
$CudaDir = Join-Path $ModelDir "cuda"
New-Item -ItemType Directory -Force -Path $CudaDir | Out-Null
$wanted = @{
    "cublas64_12.dll" = "nvidia-cublas-cu12";
    "cublasLt64_12.dll" = "nvidia-cublas-cu12";
    "cudart64_12.dll" = "nvidia-cuda-runtime-cu12"
}
foreach ($package in ($wanted.Values | Sort-Object -Unique)) {
    $have = $true
    foreach ($name in $wanted.Keys) {
        if ($wanted[$name] -eq $package -and -not (Test-Path (Join-Path $CudaDir $name))) { $have = $false }
    }
    if ($have) { continue }
    Write-Host "cuda: $package"
    $version = $versions[$package]
    $meta = Invoke-RestMethod "https://pypi.org/pypi/$package/$version/json"
    $wheel = $meta.urls | Where-Object { $_.filename -like "*win_amd64.whl" } | Select-Object -First 1
    if (-not $wheel) { throw "${package}: no win_amd64 wheel" }
    $zip = Join-Path $env:TEMP $wheel.filename
    & curl.exe -L --fail --retry 5 -o $zip $wheel.url
    $sha = (Get-FileHash -Algorithm SHA256 -Path $zip).Hash.ToLowerInvariant()
    if ($sha -ne $wheel.digests.sha256) { throw "${package}: SHA-256 mismatch" }
    $unpack = Join-Path $env:TEMP ("nvidia-" + [guid]::NewGuid().ToString("N"))
    $zipFile = $zip + ".zip"
    Copy-Item $zip $zipFile -Force
    Expand-Archive -Path $zipFile -DestinationPath $unpack -Force
    Remove-Item $zipFile -Force -ErrorAction SilentlyContinue
    foreach ($name in $wanted.Keys) {
        if ($wanted[$name] -ne $package) { continue }
        $found = Get-ChildItem $unpack -Recurse -Filter $name | Select-Object -First 1
        if ($found) { Copy-Item $found.FullName (Join-Path $CudaDir $name) -Force }
    }
    Remove-Item $unpack -Recurse -Force -ErrorAction SilentlyContinue
    Remove-Item $zip -Force -ErrorAction SilentlyContinue
}

Write-Host ""
Write-Host "models: $ModelDir"
Write-Host "next:   .\ru-reader-server.exe --no-hotkey"

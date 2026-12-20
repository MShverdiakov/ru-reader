# ru-reader, Rust service

Resident reading service: Qwen3-TTS through `qwen.dll`, voice clones, native
Russian text preparation, global hotkey, selection/clipboard reading and a
local HTTP API. Any desktop UI can drive it over HTTP.

```
ru-reader-core/     engine, native text pipeline, accent ONNX, audio, HTTP
ru-reader-server/   binary: config, hotkey, HTTP, warm-up
fetch-models.ps1    download GGUF engine/weights/CUDA (SHA-256 checked)
```

## Build

Rust GNU toolchain plus WinLibs MinGW (for `dlltool`/`as`):

```powershell
winget install BrechtSanders.WinLibs.POSIX.UCRT
cd rust
powershell -ExecutionPolicy Bypass -File build.ps1
```

`build.ps1` finds `dlltool.exe` in WinGet packages (or PATH), sets `PATH`,
builds and prints the binary path. `rust-toolchain.toml` in the repository root
selects the GNU toolchain. The project path must contain ASCII characters only:
`build.ps1` refuses others, because the GNU linker fails on Cyrillic paths.
Manual build:

```powershell
$mingw = "$env:LOCALAPPDATA\Microsoft\WinGet\Packages\BrechtSanders.WinLibs.POSIX.UCRT_Microsoft.Winget.Source_8wekyb3d8bbwe\mingw64\bin"
$env:Path = "$env:USERPROFILE\.cargo\bin;$mingw;$env:Path"
cargo build --release -p ru-reader-server
```

Binary: `rust\target\release\ru-reader-server.exe`.

The first run needs the models:

```powershell
powershell -ExecutionPolicy Bypass -File fetch-models.ps1   # Qwen GGUF + engine, ~3.4 GB
```

The reference voice «айдар» is embedded in the binary. On the first start, when
`%APPDATA%\ru-reader\voices` does not exist yet, the service copies it there and
selects it; the default speed is 1.2. To add a voice, copy `reference.wav` and
`reference.txt` into `%APPDATA%\ru-reader\voices\<name>`.

Windows 10/11. Qwen needs an NVIDIA GPU with 8 GB+. No Python, no CPU fallback.
Speeds other than 1.0 keep the voice pitch through `ffmpeg`; without it the
pitch changes.

## Run

```powershell
ru-reader-server.exe                # HTTP + hotkey
ru-reader-server.exe --no-hotkey    # for the UI to drive the API alone
ru-reader-server.exe --port 43121   # temporary alternate port
ru-reader-server.exe --hotkey caps+r
ru-reader-server.exe --say "текст"  # one-shot check, then exit
```

### Control panel

`ui\ru-reader-panel` is a native Rust window (Rune) over this API: read the
selection or stop, pick the voice, speed and pauses, start, restart or stop
the service, light and dark themes. It is optional — the hotkey works with
the panel closed. Build and run it from its own workspace:

```powershell
cd ui\ru-reader-panel
.\run.cmd
```

The panel finds `ru-reader-server.exe` next to itself or in
`rust\target\release\` (`RU_READER_SERVER` overrides) and talks to port 43120
(`RU_READER_PORT` overrides). Details: `ui\ru-reader-panel\README.md`.

The service warms the model, the voice and the embedded accent model in the
background. `/health` reports `status: "готово"` when it is ready.

Paths:

| What | Where |
| --- | --- |
| Service config | `%APPDATA%\ru-reader-rs\server.json` |
| Audio cache | `%LOCALAPPDATA%\ru-reader-rs\cache` |
| Voices | `%APPDATA%\ru-reader\voices\<name>` (`reference.wav` + `reference.txt`) |
| Qwen models | `%LOCALAPPDATA%\ru-reader\models\qwen-gguf` |

`server.json` stores the port, hotkey, seed, the chosen voice and optional
`settings` (speed, pauses, sampling). Later changes can be written through
`POST /config`.

## API

All endpoints answer JSON on `http://127.0.0.1:43120` (loopback only).

| Method | Path | Body / result |
| --- | --- | --- |
| GET | `/health` | `loaded`, `busy`, `playing`, `status`, `error`, `rtf`, `progress`, `voice`, `hotkey` |
| GET | `/state` | alias of `/health` |
| GET | `/voices` | `{voices: [{id, name, dir, duration_sec, transcript, has_en}]}` |
| GET | `/config` | server + effective settings |
| POST | `/config` | `{voice?, speed?, volume?, seed?, hotkey?, port?, pauses?, max_run_chars?, stream_chars?, temperature?, ...}`; hotkey/port need a restart |
| GET | `/cache` | `{files, bytes}` |
| DELETE | `/cache` | drop cached WAV files |
| POST | `/speak` | `{text, source?}` - queue a phrase |
| POST | `/speak_selection` | read the selection, fall back to the clipboard |
| POST | `/stop` | stop synthesis and playback |
| POST | `/toggle` | stop when busy, otherwise read the selection |
| GET | `/selection` | copy the selection and return it as `{text}` |
| POST | `/shutdown` | stop the process |

Example:

```powershell
$body = @{ text = "Проверка сервиса." } | ConvertTo-Json
$bytes = [System.Text.Encoding]::UTF8.GetBytes($body)
Invoke-RestMethod -Method Post -Uri http://127.0.0.1:43120/speak `
    -Body $bytes -ContentType "application/json; charset=utf-8"
```

`POST /speak` returns immediately (`202`); follow `/health` for progress.

## Pipeline

1. **Text preparation** - all native (`prepare.rs`): terms dictionary,
   numbers/dates/versions (`normalize.rs`), Russian cases (`numerals.rs`),
   ё/э (`orthoepy.rs`), stress (embedded ruaccent ONNX in `accent.rs`), manual
   stress and hyphen joining. No Python, no sidecar.
2. **Chunking** - prepared text is cut to `stream_chars`, each chunk is split
   at explicit pauses (dash/colon/paragraph) and into language runs, then each
   run to `max_run_chars`; unfinished pieces get a comma so the model keeps the
   continuation intonation.
3. **Synthesis** - `qt_synthesize` per piece. Latin runs use
   `reference.en.wav` with `lang="English"`; Cyrillic uses the main reference.
   A 12 ms crossfade joins pieces inside a run. Results are cached as 24 kHz
   PCM16 WAV keyed by voice, language, seed, sampling, pause settings and text.
4. **Pauses** - lead/tail trimmed to 25/75 ms; internal silences shortened to
   the comma/sentence/paragraph targets; explicit pauses are appended as
   digital silence.
5. **Speed and playback** - ffmpeg `atempo` (pitch preserved), then one
   continuous stream on a dedicated audio thread.

Measured on this machine: RTF ≈ 0.16-0.20 warm, first phrase after a cold start
takes a few seconds (model load + embedded accent model).

Qwen sampling defaults live in `qwen.rs` (`DEFAULT_TEMPERATURE = 0.6`,
`top_k = 50`, `top_p = 1.0`, talker and sub-talker). They are deliberately
lower than the engine's 0.9: on 0.9 the cloned timbre drifts between
independent fragments.

## Hotkey

One low-level keyboard hook handles every form: `caps+r`, `ctrl+alt+r`,
`ctrl+shift+f9`. A lone CapsLock press still toggles the lock; CapsLock+R opens
the selection reading instead. Injected key events are ignored unless
`RU_READER_ALLOW_INJECTED=1` (used by the smoke test).

## Known limitations

- Homograph stress («замок», «мука», «стоит») is left to the TTS model; a
  context model for omographs is not embedded yet. Manual `stress` entries win.
- `qwen.dll` paths, device and LoRA scale are currently fixed to the live
  layout (`CUDA0`, `lora_scale = 2.0`).
- The cache stores PCM16 WAV (24 kHz mono), readable by `ffmpeg` and STT tools.
- A voice sample is required. The default sample «айдар» ships with the
  speaker's written consent (`VOICE_CLONING.md`).
- Cache trimming (`cache_mb`, default 500 MB) runs at start and after every
  write, oldest WAV first; `DELETE /cache` still drops everything. `cache_mb: 0`
  disables trimming.
- The API has no authentication because it binds to loopback only.

## Smoke test

```powershell
powershell -ExecutionPolicy Bypass -File rust\smoke.ps1
```

Starts a spare instance, waits for readiness, lists voices, speaks one phrase
and shuts down. Exit code 0 and `PASS` mean the service is healthy.

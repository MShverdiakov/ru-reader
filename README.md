# ru-reader

<img src="assets/icon.png" alt="ru-reader" width="112" align="right" />

> Выдели текст, нажми `Caps+R` — и нейросеть прочитает его за тебя.
> Клонируй голос по 15-секундному отрезку и слушай, как он читает.

Резидентный сервис на Rust для Windows: читает выделенный текст русским
нейроголосом по `Caps+R`, повторное нажатие — стоп. Локально, без облака,
аккаунтов и Python.

- **Голос**: Qwen3-TTS 1.7B + LoRA `ru-stress`, клон по образцу 3–15 с.
- **Текст**: числа и даты словами, ё/э, термины и аббревиатуры, английские
  вставки.
- **Паузы**: тишина на тире, двоеточии, скобках, многоточии и абзацах.

## Быстрый старт

Нужны Windows 10/11, NVIDIA GPU 8 ГБ+ (CPU-режима нет) и Rust GNU toolchain.

```powershell
git clone https://github.com/MShverdiakov/ru-reader.git ru-reader
cd ru-reader\rust
winget install BrechtSanders.WinLibs.POSIX.UCRT
powershell -ExecutionPolicy Bypass -File build.ps1
powershell -ExecutionPolicy Bypass -File fetch-models.ps1   # ~3,4 ГБ моделей
# готовых голосов нет — добавь образец, см. раздел «Голос»
.\target\release\ru-reader-server.exe
```

Сервис слушает `http://127.0.0.1:43120`; готовность — `status: "готово"` в
`/health`, автозапуск — `install-autostart.ps1`. Необязательная панель
управления (окно на Rune) описана в `ui\ru-reader-panel\README.md`.

## Голос

Готовых голосов нет: клон — это биометрия. Положи в
`%APPDATA%\ru-reader\voices\<имя>\` образец `reference.wav` (24 кГц, моно,
3–15 с чистой речи) и его транскрипт `reference.txt`; для английских вставок —
`reference.en.wav` и `reference.en.txt`. Голос выбирается в панели управления
или в `%APPDATA%\ru-reader-rs\server.json`.

**Запрещено** клонировать голос без письменного согласия спикера — включая
голоса публичных лиц. Голоса несовершеннолетних не клонируются никогда.
Политика — `VOICE_CLONING.md`.

## API

JSON на `http://127.0.0.1:43120`: `/health`, `/voices`, `/config`, `/cache`,
`/speak`, `/speak_selection`, `/stop`, `/toggle`, `/shutdown`.

## Как это работает

Пайплайн: clean → terms → normalize → ё/э → ударения (ONNX) → переносы. Модели
скачиваются с проверкой SHA-256 в `%LOCALAPPDATA%\ru-reader\models\qwen-gguf`,
кэш — в `%LOCALAPPDATA%\ru-reader-rs\cache`. Подробности — `docs/ARCHITECTURE.md`.

## Лицензия и приватность

Код — MIT (`LICENSE`, `NOTICE`); сторонние компоненты — `THIRD_PARTY.md` и
`LICENSES/`. Всё локально: без телеметрии и логов (`PRIVACY.md`). Qwen, Windows,
NVIDIA, CUDA, FFmpeg — товарные знаки своих правообладателей; проект не связан
с ними и не одобрен ими.

Copyright (c) 2026 ru-reader contributors. MIT License.

Автор — https://t.me/neuromikhail

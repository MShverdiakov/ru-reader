# ru-reader

<img src="assets/icon.png" alt="ru-reader" width="112" align="right" />

Выдели текст, нажми `Caps+R` и нейросеть прочитает его за тебя.
Клонируй любой голос по отрезку 3–15 секунд.

сервис на Rust для Windows: читает выделенный текст русским
синтезированным голосом по `Caps+R`, повторное нажатие — стоп. Полностью локально

- **Голос**: Qwen3-TTS 1.7B + LoRA `ru-stress`, клон по образцу 3–15 с.

## Быстрый старт

Нужны Windows 10/11, NVIDIA GPU 8 ГБ+ (CPU-режима нет) и Rust; его GNU-тулчейн
подхватит `rust-toolchain.toml`. Клонируй в путь без кириллицы, например `C:\ru-reader`.

отправь своему агенту "установи мне https://github.com/MShverdiakov/ru-reader" или
```powershell
git clone https://github.com/MShverdiakov/ru-reader.git ru-reader
cd ru-reader\rust
winget install Rustlang.Rustup                        # если Rust ещё не установлен
winget install BrechtSanders.WinLibs.POSIX.UCRT
winget install Gyan.FFmpeg                               # держит высоту голоса
powershell -ExecutionPolicy Bypass -File build.ps1
powershell -ExecutionPolicy Bypass -File fetch-models.ps1   # ~3,4 ГБ моделей
```

Подробная установка, проверка и разбор ошибок — `INSTALL.md`.

**Запрещено** клонировать голос без письменного согласия спикера — включая
голоса публичных лиц. Голоса несовершеннолетних не клонируются никогда.
Политика — `VOICE_CLONING.md`.

## Панель

Необязательная панель управления на Rune: голос, скорость, паузы, запуск и
остановка сервиса.

![Панель](ui/ru-reader-panel/screenshot.png)

```powershell
cd ui\ru-reader-panel
.\run.cmd     # первая сборка около 1 ГБ
```

## API

JSON на `http://127.0.0.1:43120`: `/health`, `/voices`, `/config`, `/cache`,
`/speak`, `/speak_selection`, `/stop`, `/toggle`, `/shutdown`.

## Лицензия и приватность

Код — MIT (`LICENSE`, `NOTICE`); сторонние компоненты — `THIRD_PARTY.md` и
`LICENSES/`. Всё локально: без телеметрии и логов (`PRIVACY.md`). Qwen, Windows,
NVIDIA, CUDA, FFmpeg — товарные знаки своих правообладателей; проект не связан
с ними и не одобрен ими.

Copyright (c) 2026 ru-reader contributors. MIT License.

Автор — https://t.me/neuromikhail

# ru-reader · панель управления

Графическая оболочка резидентного Rust-сервиса ru-reader на **Rune**
(`rune` + `rune-kit` + `rune-theme-opencode`): нативное GPU-окно, светлая и
тёмная темы, без веб-движка и без Python.

![Панель](screenshot.png)

![Панель, тёмная тема, страница «Сервис»](screenshot-dark.png)

Панель можно закрыть в любой момент — сервис продолжит читать по горячей клавише.

## Страницы

| Страница | Что делает |
| --- | --- |
| **Чтение** | Прочитать выделенное, пример голоса, стоп; текущий голос, скорость и паузы |
| **Голоса** | Список клонов из `%APPDATA%\ru-reader\voices`, выбор текущего голоса |
| **Паузы** | Включение подрезки и длительности пауз после запятой, точки, абзаца, тире и скобок; сброс к значениям по умолчанию |
| **Сервис** | Состояние, адрес, горячая клавиша, RTF, кэш; запуск, перезапуск и остановка сервиса |

Внизу боковой панели: тема (**системная → светлая → тёмная**, выбор сохраняется
в `%APPDATA%\ru-reader\panel.json`) и индикатор сервиса.

## Сборка и запуск

Нужен Rust и, для GNU-тулчейна на Windows, MinGW (как в `rust/README.md`).
Первый `cargo build` скачивает Rune с GitHub и собирает около 450 крейтов.

```powershell
$mingw = "$env:LOCALAPPDATA\Microsoft\WinGet\Packages\BrechtSanders.WinLibs.POSIX.UCRT_Microsoft.Winget.Source_8wekyb3d8bbwe\mingw64\bin"
$env:Path = "$env:USERPROFILE\.cargo\bin;$mingw;$env:Path"

cd ui\ru-reader-panel
cargo run --release
```

Или `.\run.cmd` — скрипт сам добавляет `cargo` и MinGW в `PATH` и запускает
release-сборку.

Панель говорит с сервисом по `http://127.0.0.1:43120` (порт берётся из
`RU_READER_PORT`, если сервис запущен на другом):

- `GET /health` — состояние, голос, RTF, прогресс (опрос каждые 1,6 с);
- `GET /voices`, `GET/POST /config` — голос, скорость, паузы;
- `POST /speak_selection`, `POST /speak`, `POST /stop` — чтение и остановка;
- `GET /cache`, `DELETE /cache` — размер и очистка кэша синтеза;
- `POST /shutdown` — остановка сервиса (перезапуск — `shutdown`, затем запуск).

Если сервис не запущен, панель показывает офлайн-состояние, а на странице
**Сервис** есть кнопка запуска: она ищет `ru-reader-server.exe` рядом с панелью
или в `rust\target\release\`; путь можно задать в `RU_READER_SERVER`.

## Снимки без участия мыши

Для снимков страниц и тем служат переменные окружения:

```powershell
$env:RU_READER_PAGE  = "voices"   # read | voices | pauses | service
$env:RU_READER_THEME = "dark"     # light | dark, только на один запуск
cargo run --release
```

Rune умеет рендерить себя и совсем без окна. Флаги `--snap`, `--scene` и
`--scale` он читает только с feature `snap` (в release-сборке без неё они
игнорируются и открывается обычное окно):

```powershell
cargo run --release --features snap -- --snap panel.png --scene ready --scale 2
cargo run --release --features snap -- --snap panel-dark.png --scene dark --scale 2
cargo run --release --features snap -- --snap panel-voices.png --scene voices --scale 2
cargo run --release --features snap -- --snap panel-pauses.png --scene pauses --scale 2
cargo run --release --features snap -- --snap panel-service.png --scene service --scale 2
cargo run --release --features snap -- --snap panel-offline.png --scene offline --scale 2
```

Сцены `ready`, `voices`, `pauses`, `service` подставляют демо-состояние;
`dark` — тёмную тему; `offline` — выключенный сервис.

## Устройство

- `src/main.rs`: состояние, действия, опрос сервиса, темы и сцены.
- `src/shell.rs`: окно целиком — боковая панель, шапка страницы, прокрутка, тост.
- `src/pages.rs`: четыре страницы.
- `src/theme.rs`: токены дизайна — шкала отступов 8/12/16/20/24/32 и радиусы
  крупнее theme-стандарта (кнопки, поля и карточки — 4/8/12/16/20).
- `src/api.rs`: клиент HTTP API сервиса.

Логотип — `assets/icon.png` в корне репозитория: он же показывается в боковой
панели, в заголовке окна и на панели задач (через `rune::set_app_icon`), а его
копия `assets/icon.ico` встроена в `ru-reader-server.exe`.

Контролы — `rune-kit` (кнопки, переключатель, слайдеры), иконки — каталог
`rune_theme_opencode::icons`. Окно 940×720 pt, минимум 880×640.

## Версия Rune

Rune ещё pre-release и пиннится на конкретный `rev` `dev`:

```
8711d64046dbe951bc98809abde92aad220a1bc0
```

В `Cargo.toml` продублирован обязательный `[patch.crates-io]` для
`wgpu-hal`, `naga`, `winit`, `sctk-adwaita`, `parley_engine` и
`accesskit_*` — без него Rune не собирается. При обновлении `rev` меняйте
его во всех строках сразу.

Папка — отдельный Cargo workspace: она не входит в `rust/Cargo.toml` и не
мешает сборке сервиса.

## Ограничения

- Новый голос добавляется файлами: папка `%APPDATA%\ru-reader\voices\<имя>` с
  `reference.wav` и `reference.txt` (см. «Голос» в корневом `README.md`);
  страница «Голоса» показывает и выбирает уже добавленные голоса.
- Горячая клавиша принадлежит сервису; панель её только показывает.

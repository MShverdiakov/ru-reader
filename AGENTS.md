# ru-reader: установка силами агента

Инструкция для ИИ-агента: поставить ru-reader на компьютер с Windows из этого
репозитория и доказать, что программа работает. Команды рассчитаны на Windows
PowerShell 5.1 и новее; скрипты репозитория запускай с параметром
`-ExecutionPolicy Bypass -File`.

Репозиторий приватный, поэтому у того, кто клонирует, должен быть доступ к нему
на GitHub.

## Перед установкой

Проверь компьютер. Без видеокарты NVIDIA и её драйвера программа не работает:
режима работы на процессоре нет.

| Что нужно | Как проверить |
| --- | --- |
| Windows 10/11 x64 | `(Get-CimInstance Win32_OperatingSystem).Caption` |
| Видеокарта NVIDIA с 8 ГБ памяти и больше | `nvidia-smi --query-gpu=name,memory.total --format=csv` |
| Драйвер NVIDIA не ниже 527.41, лучше 576.02 и новее | `nvidia-smi --query-gpu=driver_version --format=csv` |
| 10 ГБ свободного места на диске C: | `(Get-PSDrive C).Free / 1GB` |
| Git | `git --version`; если нет — `winget install Git.Git` |
| Доступ к github.com, huggingface.co, pypi.org, crates.io | `curl.exe -s -o NUL -w "%{http_code}`n" https://huggingface.co` должно напечатать `200` |

Права администратора при проверенной установке не понадобились.

## Пути без кириллицы

Компоновщик, которым собирается проект, не открывает файлы в папках, путь к
которым содержит кириллицу или другие символы вне латиницы. Поэтому латиницей
должны быть записаны три пути: папка проекта, папка инструмента Rust и папка
пакетов Cargo. Папки данных `%APPDATA%` и `%LOCALAPPDATA%` могут быть любыми.

```powershell
(Get-Location).Path      # сюда клонируется проект
rustc --print sysroot    # папка инструмента Rust
```

Если имя учётной записи Windows записано кириллицей, Rust по умолчанию
ставится в `C:\Users\<имя>\`, и сборка падает. Тогда до установки Rust задай
другие папки в своём сеансе:

```powershell
$env:RUSTUP_HOME = "C:\rustup"
$env:CARGO_HOME = "C:\cargo"
```

Скрипты `build.ps1` и `run.ps1` найдут Rust в `C:\cargo` сами. Эти переменные
нужны в сеансе при каждой пересборке. Постоянные переменные пользователя
добавляй только с согласия пользователя.

## Установка

Клонируй репозиторий в папку без кириллицы, например `C:\ru-reader`.

```powershell
git clone https://github.com/MShverdiakov/ru-reader.git C:\ru-reader
cd C:\ru-reader\rust
winget install Rustlang.Rustup                       # если rustc ещё не установлен
winget install BrechtSanders.WinLibs.POSIX.UCRT
powershell -ExecutionPolicy Bypass -File build.ps1        # около 3 минут
powershell -ExecutionPolicy Bypass -File fetch-models.ps1 # 3,4 ГБ, 5-7 минут
```

- `winget` завершается с кодом `-1978335189`, если пакет уже установлен. Это
  не ошибка.
- Файл `rust-toolchain.toml` в корне репозитория выбирает нужный инструмент
  Rust; при первой сборке rustup скачивает его сам. Команда `rustup default`
  не нужна.
- `build.ps1` печатает путь к программе: `rust\target\release\ru-reader-server.exe`.
- `fetch-models.ps1` можно запускать повторно: существующие файлы проверяются
  по SHA-256 и не скачиваются заново. Если скрипт закончился ошибкой
  `Access to the path ... is denied`, останови сервис и запусти его снова.

## Голос

Голос — это папка `%APPDATA%\ru-reader\voices\<имя>\` с файлами `reference.wav`
(24 кГц, моно, 3–15 секунд чистой речи) и `reference.txt` с точной расшифровкой
записи. Для английских вставок добавляются `reference.en.wav` и
`reference.en.txt`.

Правила файла `VOICE_CLONING.md` обязательны и для агента: голос можно
клонировать только с письменного согласия самого говорящего, а голоса
публичных людей и несовершеннолетних запрещены. Не создавай клон голоса
человека по своему усмотрению; попроси образец у пользователя.

Для технической проверки синтеза подходит голосовая функция Windows: она не
принадлежит человеку. Запиши фразу в файл `reference.txt` в кодировке UTF-8,
создай рядом `reference.wav` и удали папку после проверки.

```powershell
$dir = "$env:APPDATA\ru-reader\voices\test"
$text = (Get-Content "$dir\reference.txt" -Encoding UTF8 -Raw).Trim()
Add-Type -AssemblyName System.Speech
$synth = New-Object System.Speech.Synthesis.SpeechSynthesizer
$ru = $synth.GetInstalledVoices() | Where-Object { $_.VoiceInfo.Culture.Name -like "ru*" } | Select-Object -First 1
if ($ru) { $synth.SelectVoice($ru.VoiceInfo.Name) }
$format = New-Object System.Speech.AudioFormat.SpeechAudioFormatInfo(24000, [System.Speech.AudioFormat.AudioBitsPerSample]::Sixteen, [System.Speech.AudioFormat.AudioChannel]::Mono)
$synth.SetOutputToWaveFile("$dir\reference.wav", $format)
$synth.Speak($text)
$synth.Dispose()
```

На свежей установке единственный голос выбирается сам. Пустое поле `voice` в
ответе `/health` означает, что голосов нет.

## Проверка

Запусти сервис из папки `rust`; он работает, пока его не остановят. Жди в
ответе `/health` поле `status` со значением `готово`.

```powershell
.\target\release\ru-reader-server.exe
```

```powershell
Invoke-RestMethod http://127.0.0.1:43120/health
$body = @{ text = "Проверка установки: сегодня 20 декабря 2026 года." } | ConvertTo-Json -Compress
Invoke-RestMethod -Method Post http://127.0.0.1:43120/speak -Body ([Text.Encoding]::UTF8.GetBytes($body)) -ContentType "application/json; charset=utf-8"
```

Запрос `/speak` возвращается сразу. Дальше опрашивай `/health`, пока `busy` и
`playing` не станут `false`, а `progress.done` не станет больше нуля. Непустое
поле `error` означает, что чтение не удалось.

Дымовой тест запускает запасной экземпляр сервиса на порту 43129, произносит
фразу и останавливает его. Нужен хотя бы один голос. Ответ `PASS` и код
выхода 0 означают, что сервис исправен.

```powershell
powershell -ExecutionPolicy Bypass -File smoke.ps1
```

Горячая клавиша по умолчанию — `Caps+R`: первое нажатие читает выделенный
текст или текст из буфера обмена, второе останавливает чтение. Нажатия,
отправленные программно, сервис игнорирует. Для проверки скриптом запусти
сервис с переменной окружения `RU_READER_ALLOW_INJECTED=1`. Настоящее нажатие
клавиш проверить сам ты не можешь — попроси пользователя.

Панель управления необязательна. Она ищет сервис на порту 43120; переменная
окружения `RU_READER_PORT` задаёт другой порт.

```powershell
cd C:\ru-reader\ui\ru-reader-panel
.\run.cmd     # первая сборка около 4 минут и 1 ГБ
```

Автозапуск добавляй только по просьбе пользователя. Скрипт
`install-autostart.ps1` записывает в реестр путь к текущей папке проекта, а
`install-autostart.ps1 -Remove` убирает запись.

## Если что-то не работает

| Сообщение | Причина | Что делать |
| --- | --- | --- |
| `linker link.exe not found` | Сборка идёт инструментом MSVC | Убедись, что в корне репозитория есть `rust-toolchain.toml`, и обнови репозиторий |
| `project path has non-ASCII characters` | Проект лежит в папке с кириллицей | Перемести репозиторий, например в `C:\ru-reader` |
| `Rust toolchain folder has non-ASCII characters` | Инструмент Rust лежит в папке с кириллицей | Задай `RUSTUP_HOME` и `CARGO_HOME` латиницей и установи инструмент туда |
| `MinGW (dlltool.exe) not found` | WinLibs не установлен | `winget install BrechtSanders.WinLibs.POSIX.UCRT` |
| `no win_amd64 wheel` | Устаревший `fetch-models.ps1` | Обнови репозиторий и повтори загрузку моделей |
| `Access to the path ... is denied` в `fetch-models.ps1` | Запущенный сервис держит файлы движка | Останови сервис запросом `POST /shutdown` и повтори скрипт |
| `модель не загружена` | Модели не скачаны или повреждены | Повтори `fetch-models.ps1` |
| `init CUDA0 failed` | Видеокарта или драйвер не подходят | Проверь `nvidia-smi` и обнови драйвер |
| `cannot bind 127.0.0.1:43120` | Порт занят, чаще всего вторым экземпляром сервиса | Останови лишний экземпляр через `POST /shutdown` или запусти с `--port` |
| `voice not found` | Голоса нет | Добавь голос, как описано выше |
| `smoke.ps1`: `service did not become ready in 60 s` | Модель не загрузилась | Запусти сервис вручную и прочитай его вывод в потоке ошибок |

## Правила работы на компьютере пользователя

- Одновременно работает один экземпляр сервиса с горячей клавишей. Для опытов
  запускай второй с ключами `--no-hotkey --port 43129`.
- Останавливай сервис запросом `POST /shutdown`, а не принудительным
  завершением процесса.
- Чтение выделенного текста и горячая клавиша посылают в активное окно
  сочетание Ctrl+C и заменяют текст в буфере обмена. Перед такой проверкой
  сохрани содержимое буфера и верни его после.
- Не меняй глобальные настройки без согласия пользователя: переменные
  окружения, команду `rustup default`, переменную `PATH`.
- Не добавляй образцы голосов в репозиторий и не отправляй их в сеть.
- Скорость выше или ниже 1.0 без программы ffmpeg меняет высоту голоса. Для
  чтения с сохранением высоты установи ffmpeg: `winget install Gyan.FFmpeg`.

## Что проверено

Всё перечисленное проверено на одном компьютере: Windows 11, видеокарта
RTX 5070 с 12 ГБ памяти, драйвер NVIDIA 617.42. Там же воспроизведены и
исправлены ошибки из таблицы. Условия кириллического имени учётной записи
имитировались папками с кириллицей в пути.

Не проверялось: другие видеокарты и драйверы, Windows 10, установка Git и Rust
через winget с нуля.

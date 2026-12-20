# Privacy

`ru-reader` is a local Windows service. It does not send selected text, audio,
voice samples or usage data to the developer.

## What stays on your machine

- Selected text is read through the clipboard, synthesized locally and played
  locally.
- Cloned voices are stored in `%APPDATA%\ru-reader`, settings in
  `%APPDATA%\ru-reader-rs`, the cache of generated audio in
  `%LOCALAPPDATA%\ru-reader-rs`, and the downloaded models and dictionaries in
  `%LOCALAPPDATA%\ru-reader`.
- The reference voice «айдар» ships inside the program; on the first start the
  service copies it to `%APPDATA%\ru-reader\voices` and selects it.
- Voice references (`reference.wav`, `reference.txt`, `reference.en.wav`,
  `reference.en.txt`) are personal/biometric data. Delete the voice folder to
  remove them.

## Network access

The only network requests are downloads of models and the GGUF engine:

- GitHub releases (`qwentts.cpp`);
- Hugging Face (`Qwen3-TTS`, `Serveurperso/Qwen3-TTS-GGUF`,
  `siriusfreak/qwen3-tts-12hz-1.7b-ru-stress-cf`);
- PyPI (NVIDIA CUDA wheels).

Those services see your IP address, as with any download. No account is
required.

## Logs

The release does not write log files and does not store selected text or
generated audio in logs. The service prints short diagnostics to `stderr`
(status, character counts, errors); these messages do not contain the text
being read.

## Deleting data

Remove `%APPDATA%\ru-reader`, `%APPDATA%\ru-reader-rs`,
`%LOCALAPPDATA%\ru-reader` and `%LOCALAPPDATA%\ru-reader-rs` to delete voices,
cache, settings and downloaded models.

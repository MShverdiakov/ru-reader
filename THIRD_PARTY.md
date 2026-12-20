# Third-party notices

`ru-reader` itself is licensed under the MIT License (see `LICENSE`).
This file lists third-party components, their licenses and copyright notices.
The full Apache-2.0 text is in `LICENSES/Apache-2.0.txt`; the MIT text is
reproduced below.

## Embedded in this repository

| Component | Where | License | Copyright / source |
|---|---|---|---|
| `hard_e.json` | `rust/ru-reader-core/src/data/hard_e.json` | Apache-2.0 | Based on `hard_e_ru.json` from https://github.com/ilyautov/rusvoice (Apache-2.0). Modified: added orthoepic entries. See `LICENSES/Apache-2.0.txt`. |
| `peyo-safe.txt` | `rust/ru-reader-core/src/data/peyo-safe.txt` | MIT | Safe «ё» dictionary from `peyo`, a pure-Python port of `eyo-kernel`. Copyright (c) 2025 Denis Seleznev; Copyright (c) 2026 Evgeny Ponomarev. |
| `ruaccent/model.onnx` | `rust/ru-reader-core/src/data/ruaccent/model.onnx` | MIT | Character-level accent model from https://huggingface.co/ruaccent/accentuator. Copyright 2026 Denis Petrov. |
| `ruaccent/vocab.txt`, `ruaccent/omographs.txt` | `rust/ru-reader-core/src/data/ruaccent/` | MIT | Vocabulary and omograph list from the same ruaccent model. Copyright 2026 Denis Petrov. |
| voicy text-preparation approach | `rust/ru-reader-core/src/pronounce.rs`, `prepare.rs` | MIT | Adapted from https://github.com/olluorg/voicy (`rust/core/src/textprep.rs`). Copyright (c) 2026 olluorg. See `rust/ru-reader-core/src/data/LICENSE-voicy.txt`. |
| `pronunciation.json` | `rust/ru-reader-core/src/data/pronunciation.json` | MIT (project) | Original ru-reader data. |

## Downloaded at runtime (not part of this repository)

| Component | License | Copyright / source |
|---|---|---|
| Qwen3-TTS 12 Hz 1.7B Base | Apache-2.0 | https://huggingface.co/Qwen/Qwen3-TTS-12Hz-1.7B-Base |
| `Serveurperso/Qwen3-TTS-GGUF` (tokenizer and talker GGUF) | Apache-2.0 | https://huggingface.co/Serveurperso/Qwen3-TTS-GGUF |
| `siriusfreak/qwen3-tts-12hz-1.7b-ru-stress-cf` (LoRA) | Apache-2.0 | https://huggingface.co/siriusfreak/qwen3-tts-12hz-1.7b-ru-stress-cf |
| `qwentts.cpp` / `qwen.dll` | MIT | https://github.com/timoncool/qwentts.cpp, Copyright (c) 2023-2026 The omnivoice.cpp authors |
| NVIDIA cuBLAS / cudart DLLs | NVIDIA CUDA EULA (proprietary) | Downloaded from NVIDIA wheels on PyPI. **Not redistributed by this project.** Do not bundle these DLLs in a release archive. |
| FFmpeg | GPL/LGPL (depends on build) | External program used for `atempo`; **not bundled**. Install it yourself and comply with its license. |

Model weights and the GGUF engine are downloaded by `rust/fetch-models.ps1`
into `%LOCALAPPDATA%\ru-reader\models\qwen-gguf`; they are not part of this
repository.

## MIT components

The following components are licensed under the MIT License:

- voicy — Copyright (c) 2026 olluorg
- peyo / eyo-kernel dictionary — Copyright (c) 2025 Denis Seleznev; Copyright (c) 2026 Evgeny Ponomarev
- ruaccent model and dictionaries — Copyright 2026 Denis Petrov
- qwentts.cpp — Copyright (c) 2023-2026 The omnivoice.cpp authors

MIT License

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

## Apache-2.0 components

`hard_e.json` is distributed under the Apache License, Version 2.0. The full
text is in `LICENSES/Apache-2.0.txt`.

The Qwen3-TTS models, the Serveurperso GGUF conversion and the ru-stress LoRA
are also distributed under Apache-2.0 by their authors. They are downloaded at
runtime and are not redistributed by this project.

## Trademarks

Qwen, Windows, NVIDIA, CUDA, FFmpeg and other names are
trademarks of their respective owners. This project is not affiliated with or
endorsed by them; the names are used only to describe compatibility,
pronunciation or third-party components.

## Voice cloning

Voice cloning is subject to `VOICE_CLONING.md`. The repository ships one
reference voice sample, «айдар», included with the prior written consent of its
speaker. Any other cloned voice is personal/biometric data and must be used
only with the speaker's prior written consent.

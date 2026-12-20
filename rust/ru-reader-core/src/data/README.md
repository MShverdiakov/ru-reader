# Embedded text data

Everything the Rust pipeline needs is compiled with `include_str!` /
`include_bytes!`; no Python and no runtime downloads.

| File | What it does | License / copyright |
| --- | --- | --- |
| `hard_e.json` | Loanwords where «е» after a hard consonant reads as «э» (модель → модэль). | Apache-2.0. Based on `hard_e_ru.json` from https://github.com/ilyautov/rusvoice; modified (added orthoepic entries). See `LICENSES/Apache-2.0.txt`. |
| `peyo-safe.txt` | Safe «ё» dictionary (peyo) used by `orthoepy`. | MIT. Copyright (c) 2025 Denis Seleznev; Copyright (c) 2026 Evgeny Ponomarev. |
| `pronunciation.json` | IT terms and abbreviations, manual stress, the `Qwen TTS` mapping. | MIT (project). |
| `ruaccent/model.onnx` | ruaccent character-level accent model (0.8 MB). | MIT. Copyright 2026 Denis Petrov. |
| `ruaccent/vocab.txt` | Character vocabulary for the accent model. | MIT. Copyright 2026 Denis Petrov. |
| `ruaccent/omographs.txt` | Words whose stress is context-dependent; left unaccented. | MIT. Copyright 2026 Denis Petrov. |
| `LICENSE-voicy.txt` | Attribution for the voicy text-preparation approach. | MIT. Copyright (c) 2026 olluorg. |
| `aydar/` | Reference voice «айдар»: `reference.wav`, `reference.txt`, `reference.en.wav`, `reference.en.txt`, `meta.json`. Copied into `%APPDATA%\ru-reader\voices` on the first start. | Project asset, included with the written consent of its speaker. See `VOICE_CLONING.md`. |

The ruaccent files come from `ruaccent/accentuator` on Hugging Face
(`nn/nn_accent/model.onnx`, `vocab.txt` and `dictionary/omographs.json.gz`),
MIT. The omograph list is stored as one word per line.

The full third-party notices are in `THIRD_PARTY.md` at the repository root.

After editing a data file, run `cargo clean` once if the change does not appear
in the binary: Cargo does not always notice `include_str!` changes when the
file mtime is older than the last build.

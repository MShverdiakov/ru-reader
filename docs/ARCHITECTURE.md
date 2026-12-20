# Architecture and implementation notes

## Pipeline

```
selection / HTTP / hotkey
        │
        ▼
prepare (ru-reader-core/src/prepare.rs)
  clean → terms (pronunciation.json) → normalize (числа/даты/версии)
        → terms again → ё/э (orthoepy) → accent ONNX → manual stress
        → hyphen join
        │
        ▼
chunks → split_pauses → language runs (ru ↔ en)
        │
        ▼
Qwen3-TTS GGUF (qwen.dll, CUDA)  →  PCM 24 kHz
        │
        ▼
trim → pause caps → explicit silence → atempo → speakers
```

No Python: the accent model, dictionaries and all text rules are compiled into
`ru-reader-core`.

## Why numbers are words

Qwen reads short integers, but `1 200 000` becomes “один две сто ноль”,
`1200000` — “двенадцать тысяч”, and `3.12` can produce **empty audio**. For any
Russian text numbers are spelled out: `1 200 000 → миллион двести тысяч`,
`3.12 → три точка двенадцать`, `12.05.2026 → двенадцатого мая…` (case follows
`с/по/до/к`). Pure-English input keeps digits.

Code-like tokens are protected: `Qwen3-TTS → Qwen TTS` (English reference),
`GPT-4`, `RTX 5070`, `127.0.0.1`, `v5.6`. Integers of 10+ digits are read
digit-by-digit; 7–9 digits are quantities.

## Stress

`accent.rs` embeds the ruaccent character-level ONNX model (0.8 MB, MIT),
its vocabulary and the list of omographs. Per word:

- manual acute or `+` wins;
- `ё` is already stressed;
- omographs («замок», «мука», «стоит») are left unaccented — the TTS resolves
  them from context, while a blind dictionary is wrong half the time;
- function words (`на`, `по`, `для`, letter names) are skipped;
- the model returns one `+`, converted to U+0301 after the vowel.

Manual `stress` in `pronunciation.json` covers exceptions (`тире → тирэ́`,
`оно → оно́`, `звонит → звони́т`).

## Language runs

`runs.rs` splits mixed text by script. Latin runs go to the English reference
(`reference.en.wav`) with `lang="English"`; Cyrillic runs use the main
reference. One-letter runs are absorbed into a neighbour, so a leading «В» is
not lost. If there is no English reference, everything is read by the Russian
one.

## Pauses

| Sign | Target |
|---|---|
| `—` | 200 ms |
| `:` | 250 ms |
| `;` | 300 ms |
| `…` | 450 ms |
| `(` | 350 ms before the insertion |
| paragraph (`\n\n` → U+E000) | 500 ms |

Commas and periods are natural model pauses; `pauses.shorten` caps them at
120/350/500 ms. Explicit silence is appended **after** trimming the segment,
so the target is exact. `split_pauses` only splits at explicit punctuation and
paragraph marks; long runs still go through sentence chunking.

## Errors worth remembering

- **Cargo does not always notice `include_str!` data edits** if the data file
  mtime is older than the last build. If a dictionary change does not show up,
  run `cargo clean` once.
- **Two qwen.dll copies**: one worker thread owns the engine; HTTP handlers talk
  to it through a command channel.
- **MinGW for the Rust build**: `dlltool`/`as` from WinLibs are required for the
  GNU target; `build.ps1` finds them.
- **Truncated clone reference**: a transcript without final punctuation makes
  Qwen continue the reference. Best fix: a complete 10–15 s sample; otherwise
  the service adds a leading dash.
- **Cache key**: voice, speed, seed, language, pause settings, sampling and the
  prepared text.

## Measurements (RTX 5070, Q8 GGUF, ru-stress)

| Metric | Value |
|---|---|
| RTF (warm) | 0.16–0.20 |
| First audio | 0.03–0.5 s after warm-up |
| Model load | 1.2–2.3 s |
| VRAM | ~3.2 GB |
| Long text 58 s | timbre cosine 0.998, no clipping |
| Pauses | explicit within 20–30 ms of target |
| Numbers/dates | WER 0.00 on the eval set |

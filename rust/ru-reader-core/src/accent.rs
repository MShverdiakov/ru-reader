use std::cell::RefCell;
use std::collections::HashSet;
use std::io::Cursor;
use std::sync::Arc;

use tract_onnx::prelude::*;

const MODEL: &[u8] = include_bytes!("data/ruaccent/model.onnx");
const VOCAB: &str = include_str!("data/ruaccent/vocab.txt");
const OMOGRAPHS: &str = include_str!("data/ruaccent/omographs.txt");
const PRIMARY_ID: usize = 1;
const THRESHOLD: f32 = 0.55;
const ACUTE: char = '\u{0301}';

type Runnable = Arc<tract_onnx::tract_core::plan::SimplePlan<TypedFact, Box<dyn TypedOp>>>;

struct Accent {
    model: Runnable,
    vocab: Vec<String>,
    omographs: HashSet<&'static str>,
}

const NO_STRESS: &[&str] = &[
    "а", "без", "бы", "в", "во", "во-первых", "во-вторых", "для", "до", "же", "за", "и", "из", "к",
    "ко", "как", "ли", "между", "на", "над", "не", "ни", "но", "о", "об", "около", "от", "перед",
    "по", "под", "после", "при", "про", "с", "со", "так", "там", "то", "тут", "у", "через", "чем",
    "что", "ай", "би", "си", "ди", "эф", "джи", "эйч", "кей", "эл", "эм", "эн", "оу", "пи", "кью",
    "ар", "эс", "ти", "ю", "ви", "дабл", "уай", "зэд", "экс", "икс", "эль", "ку", "тэ",
];

thread_local! {
    static ACCENT: RefCell<Option<Accent>> = const { RefCell::new(None) };
}

fn load() -> Option<Accent> {
    let model = tract_onnx::onnx()
        .model_for_read(&mut Cursor::new(MODEL))
        .ok()?
        .into_optimized()
        .ok()?
        .into_runnable()
        .ok()?;
    let vocab = VOCAB
        .lines()
        .map(|line| line.trim_end_matches('\r').to_string())
        .collect();
    let omographs = OMOGRAPHS
        .lines()
        .map(|line| line.trim_end_matches('\r'))
        .filter(|line| !line.is_empty())
        .collect();
    Some(Accent {
        model,
        vocab,
        omographs,
    })
}

fn id_of(accent: &Accent, token: &str) -> i64 {
    accent
        .vocab
        .iter()
        .position(|item| item == token)
        .or_else(|| accent.vocab.iter().position(|item| item == "[unk]"))
        .unwrap_or(0) as i64
}

fn softmax3(values: [f32; 3]) -> [f32; 3] {
    let max = values.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
    let mut out = [0.0f32; 3];
    let mut sum = 0.0f32;
    for (index, value) in values.iter().enumerate() {
        out[index] = (value - max).exp();
        sum += out[index];
    }
    for value in &mut out {
        *value /= sum;
    }
    out
}

fn stressed_position(accent: &Accent, chars: &[char]) -> Option<usize> {
    let mut ids = vec![id_of(accent, "[bos]")];
    ids.extend(chars.iter().map(|ch| id_of(accent, &ch.to_string())));
    ids.push(id_of(accent, "[eos]"));
    let length = ids.len();
    let tensor = |values: &[i64]| -> Option<Tensor> {
        Tensor::from_shape(&[1, length], values).ok()
    };
    let outputs = accent
        .model
        .run(tvec![
            tensor(&ids)?.into_tvalue(),
            tensor(&vec![1; length])?.into_tvalue(),
            tensor(&vec![0; length])?.into_tvalue()
        ])
        .ok()?;
    let logits = outputs[0].to_plain_array_view::<f32>().ok()?;
    let shape = logits.shape();
    if shape.len() != 3 || shape[0] != 1 || shape[1] != length || shape[2] < 3 {
        return None;
    }
    let mut best: Option<(f32, usize)> = None;
    for position in 0..chars.len() {
        let probs = softmax3([
            logits[[0, position + 1, 0]],
            logits[[0, position + 1, 1]],
            logits[[0, position + 1, 2]],
        ]);
        let argmax = probs
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .map_or(0, |(index, _)| index);
        if argmax == PRIMARY_ID
            && probs[PRIMARY_ID] >= THRESHOLD
            && best.map_or(true, |(score, _)| probs[PRIMARY_ID] > score)
        {
            best = Some((probs[PRIMARY_ID], position));
        }
    }
    best.map(|(_, position)| position)
}

fn accent_word(accent: &Accent, word: &str) -> String {
    let lower = word.to_lowercase();
    let chars: Vec<char> = lower.chars().collect();
    let skip = !(2..=60).contains(&chars.len())
        || NO_STRESS.contains(&lower.as_str())
        || lower.contains('+')
        || accent.omographs.contains(lower.as_str())
        || !chars.iter().any(|ch| ('а'..='я').contains(ch))
        || chars.iter().any(|ch| *ch == 'ё' || *ch == ACUTE);
    let Some(position) = (!skip).then(|| stressed_position(accent, &chars)).flatten() else {
        return word.to_string();
    };
    let byte: usize = chars[..position].iter().map(|ch| ch.len_utf8()).sum();
    let mut out = lower;
    out.insert(byte, '+');
    if word.chars().next().map(|ch| ch.is_uppercase()).unwrap_or(false) {
        if let Some(first) = out.chars().next() {
            out.replace_range(0..first.len_utf8(), &first.to_uppercase().to_string());
        }
    }
    out
}

pub fn apply(text: &str) -> String {
    if text.is_empty() {
        return String::new();
    }
    ACCENT.with(|cell| {
        let mut slot = cell.borrow_mut();
        if slot.is_none() {
            *slot = load();
        }
        let Some(accent) = slot.as_ref() else {
            return text.to_string();
        };
        let mut out = String::with_capacity(text.len() + text.len() / 6);
        let mut word = String::new();
        for ch in text.chars() {
            if crate::text::is_word_char(ch) {
                word.push(ch);
            } else {
                out.push_str(&accent_word(accent, &word));
                out.push(ch);
                word.clear();
            }
        }
        out.push_str(&accent_word(accent, &word));
        crate::text::plus_to_acute(&out)
    })
}

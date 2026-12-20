use std::collections::HashMap;
use std::sync::LazyLock;

use serde_json::Value;

const DATA: &str = include_str!("data/pronunciation.json");
const ACUTE: char = '\u{0301}';

struct Tables {
    terms: Vec<(String, String)>,
    stress: HashMap<String, String>,
}

static TABLES: LazyLock<Tables> = LazyLock::new(|| {
    let raw: Value = serde_json::from_str(DATA).unwrap_or(Value::Null);
    let pairs = |field: &str| -> Vec<(String, String)> {
        raw.get(field)
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
            .filter_map(|(key, value)| {
                let value = value.get("say").and_then(Value::as_str).or_else(|| value.as_str())?;
                (!key.trim().is_empty() && !value.trim().is_empty())
                    .then(|| (key.trim().to_string(), value.trim().to_string()))
            })
            .collect()
    };
    let mut terms = pairs("terms");
    terms.sort_by(|a, b| b.0.len().cmp(&a.0.len()));
    let stress = pairs("stress")
        .into_iter()
        .map(|(word, value)| (word.to_lowercase(), value))
        .collect();
    Tables { terms, stress }
});

fn is_word(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_' || ch == ACUTE
}

fn boundary_left(text: &str, start: usize) -> bool {
    let before: Vec<char> = text[..start].chars().rev().take(2).collect();
    let word_before = before.first().map(|c| is_word(*c)).unwrap_or(false);
    let joined = before.len() == 2 && is_word(before[1]) && matches!(before[0], '-' | '_' | '.');
    !word_before && !joined
}

fn boundary_right(text: &str, end: usize) -> bool {
    let mut chars = text[end..].chars();
    !match chars.next() {
        Some(ch) if is_word(ch) => true,
        Some('.') => chars.next().map(|c| c.is_ascii_digit()).unwrap_or(false),
        _ => false,
    }
}

fn replace_term(text: &str, term: &str, say: &str, saved: &mut Vec<String>) -> (String, usize) {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    let mut offset = 0;
    let mut count = 0;
    while let Some(found) = rest.find(term) {
        let start = offset + found;
        let end = start + term.len();
        if boundary_left(text, start) && boundary_right(text, end) {
            out.push_str(&text[offset..start]);
            out.push_str(&format!("\u{e100}{}\u{e101}", saved.len()));
            saved.push(say.to_string());
            count += 1;
        } else {
            out.push_str(&text[offset..end]);
        }
        offset = end;
        rest = &text[end..];
    }
    out.push_str(&text[offset..]);
    (out, count)
}

pub fn apply(text: &str) -> (String, Vec<String>) {
    let mut current = text.to_string();
    let mut saved: Vec<String> = Vec::new();
    let mut hits = Vec::new();
    for (term, say) in &TABLES.terms {
        let (next, count) = replace_term(&current, term, say, &mut saved);
        if count > 0 {
            hits.push(format!("{term} → {say}"));
            current = next;
        }
    }
    for (index, say) in saved.iter().enumerate() {
        current = current.replace(&format!("\u{e100}{index}\u{e101}"), say);
    }
    (current, hits)
}

pub fn apply_stress(text: &str) -> String {
    if text.is_empty() {
        return String::new();
    }
    let mut out = String::with_capacity(text.len());
    let mut word = String::new();
    let flush = |word: &mut String, out: &mut String| {
        if word.is_empty() {
            return;
        }
        let plain = word.replace(ACUTE, "").to_lowercase();
        match TABLES.stress.get(&plain) {
            Some(value) if word.chars().next().map(|c| c.is_uppercase()).unwrap_or(false) => {
                let mut chars = value.chars();
                if let Some(first) = chars.next() {
                    out.extend(first.to_uppercase());
                    out.push_str(chars.as_str());
                }
            }
            Some(value) => out.push_str(value),
            None => out.push_str(word),
        }
        word.clear();
    };
    for ch in text.chars() {
        if crate::text::is_word_char(ch) {
            word.push(ch);
        } else {
            flush(&mut word, &mut out);
            out.push(ch);
        }
    }
    flush(&mut word, &mut out);
    crate::text::plus_to_acute(&out)
}

const RUN_LIMIT: usize = 12;
const MIN_RUN_LETTERS: usize = 2;

fn script(ch: char) -> &'static str {
    if ('\u{0400}'..='\u{04ff}').contains(&ch) {
        "cyr"
    } else if ch.is_ascii_alphabetic() || ('\u{00c0}'..='\u{024f}').contains(&ch) {
        "latin"
    } else {
        ""
    }
}

pub fn split_runs(text: &str) -> Vec<(String, &'static str)> {
    let mut runs: Vec<(String, &'static str)> = Vec::new();
    let mut pending = String::new();
    for ch in text.chars() {
        let kind = script(ch);
        if kind.is_empty() {
            if let Some(last) = runs.last_mut() {
                last.0.push(ch);
            } else {
                pending.push(ch);
            }
            continue;
        }
        if let Some(last) = runs.last_mut() {
            if last.1 == kind {
                last.0.push(ch);
                continue;
            }
        }
        let mut chunk = std::mem::take(&mut pending);
        chunk.push(ch);
        runs.push((chunk, kind));
    }
    if runs.is_empty() {
        let stripped = text.trim();
        return if stripped.is_empty() {
            Vec::new()
        } else {
            vec![(stripped.to_string(), "")]
        };
    }
    runs
}

fn join(left: &str, right: &str) -> String {
    let left = left.trim_end();
    let right = right.trim_start();
    if left.is_empty() {
        return right.to_string();
    }
    if right.is_empty() {
        return left.to_string();
    }
    let first = right.chars().next().unwrap_or(' ');
    let last = left.chars().last().unwrap_or(' ');
    if ",.;:!?…)]}".contains(first) || "([{".contains(last) {
        format!("{left}{right}")
    } else {
        format!("{left} {right}")
    }
}

fn absorb_short(runs: &mut Vec<(String, String)>) {
    let mut index = 0;
    while index < runs.len() {
        let short = runs[index].0.chars().filter(|ch| ch.is_alphabetic()).count() < MIN_RUN_LETTERS;
        if !short || runs.len() == 1 {
            index += 1;
            continue;
        }
        let same = |other: usize| runs[other].1.eq_ignore_ascii_case(&runs[index].1);
        let target = match (index.checked_sub(1), (index + 1 < runs.len()).then_some(index + 1)) {
            (Some(prev), Some(_)) if same(prev) => Some(prev),
            (Some(_), Some(next)) if same(next) => Some(next),
            (Some(prev), _) => Some(prev),
            (None, next) => next,
        };
        let Some(target) = target else {
            break;
        };
        if target < index {
            let chunk = runs.remove(index).0;
            runs[target].0 = join(&runs[target].0, &chunk);
            index = index.saturating_sub(1);
        } else {
            let (chunk, language) = runs.remove(target);
            runs[index] = (join(&runs[index].0, &chunk), language);
        }
    }
}

fn coalesce(runs: Vec<(String, String)>) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for (chunk, language) in runs {
        if let Some(last) = out.last_mut() {
            if last.1.eq_ignore_ascii_case(&language) {
                last.0 = join(&last.0, &chunk);
                continue;
            }
        }
        out.push((chunk, language));
    }
    out
}

pub fn plan_languages(
    text: &str,
    base_language: &str,
    latin_language: &str,
) -> Option<(Vec<String>, Vec<String>)> {
    let runs: Vec<(String, &str)> = split_runs(text)
        .into_iter()
        .filter(|(chunk, _)| !chunk.trim().is_empty())
        .collect();
    if runs.is_empty() || runs.len() > RUN_LIMIT || runs.iter().all(|(_, kind)| kind == &runs[0].1) {
        return None;
    }
    let mut tagged: Vec<(String, String)> = runs
        .into_iter()
        .map(|(chunk, kind)| {
            let language = if kind == "latin" {
                latin_language
            } else {
                base_language
            };
            (chunk.trim().to_string(), language.to_string())
        })
        .collect();
    absorb_short(&mut tagged);
    let tagged = coalesce(tagged);
    let total = tagged.len();
    let mut texts = Vec::with_capacity(total);
    let mut languages = Vec::with_capacity(total);
    for (index, (chunk, language)) in tagged.into_iter().enumerate() {
        let mut chunk = chunk.trim().to_string();
        let ends_with_word = chunk.chars().last().map(|c| c.is_alphanumeric()).unwrap_or(false);
        if index + 1 < total && ends_with_word {
            chunk.push(',');
        }
        texts.push(chunk);
        languages.push(language);
    }
    Some((texts, languages))
}

#[cfg(test)]
mod tests {
    use super::{plan_languages, split_runs};

    #[test]
    fn splits_scripts_and_keeps_digits() {
        let runs = split_runs("RTX 5070 и OpenCode.");
        assert_eq!(runs[0].1, "latin");
        assert!(runs[0].0.contains("5070"));
        assert!(runs.iter().any(|(_, kind)| *kind == "cyr"));
    }

    #[test]
    fn plans_two_languages() {
        let (texts, langs) =
            plan_languages("Мы используем Rust и Qwen TTS.", "Russian", "English").unwrap();
        assert!(texts.len() >= 2);
        assert!(langs.iter().any(|lang| lang == "English"));
        assert!(langs.iter().any(|lang| lang == "Russian"));
    }

    #[test]
    fn homogeneous_text_is_one_call() {
        assert!(plan_languages("Только русский текст.", "Russian", "English").is_none());
        assert!(plan_languages("Only English text.", "Russian", "English").is_none());
    }
}

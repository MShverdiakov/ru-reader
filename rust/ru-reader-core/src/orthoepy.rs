use std::cmp::Reverse;
use std::collections::HashMap;
use std::sync::LazyLock;

use serde::Deserialize;

pub const ACUTE: char = '\u{0301}';

const HARD_E: &str = include_str!("data/hard_e.json");
const PEYO_SAFE: &str = include_str!("data/peyo-safe.txt");

fn is_cyr(c: char) -> bool {
    ('\u{0410}'..='\u{044f}').contains(&c) || c == 'Ё' || c == 'ё'
}

fn is_low_cyr(c: char) -> bool {
    ('\u{0430}'..='\u{044f}').contains(&c) || c == 'ё'
}

fn is_latin(c: char) -> bool {
    c.is_ascii_alphabetic()
}

fn is_letter(c: char) -> bool {
    is_cyr(c) || is_latin(c)
}

fn lower(c: char) -> char {
    c.to_lowercase().next().unwrap_or(c)
}

fn upper(c: char) -> char {
    c.to_uppercase().next().unwrap_or(c)
}

const YO_SUPPLEMENT: &[(&str, &str)] = &[
    ("еж", "ёж"),
    ("ежа", "ёжа"),
    ("ежу", "ёжу"),
    ("ежом", "ёжом"),
    ("еже", "ёже"),
    ("ежи", "ёжи"),
    ("ежей", "ёжей"),
    ("ежам", "ёжам"),
    ("ежами", "ёжами"),
    ("ежах", "ёжах"),
    ("свекла", "свёкла"),
    ("свеклы", "свёклы"),
    ("свекле", "свёкле"),
    ("свеклу", "свёклу"),
    ("свеклой", "свёклой"),
    ("свеклою", "свёклою"),
    ("свекол", "свёкол"),
    ("полет", "полёт"),
    ("полетный", "полётный"),
    ("полетная", "полётная"),
    ("полетное", "полётное"),
    ("полетные", "полётные"),
    ("полетного", "полётного"),
    ("полетной", "полётной"),
    ("полетных", "полётных"),
    ("полетным", "полётным"),
    ("полетными", "полётными"),
    ("объем", "объём"),
    ("объемный", "объёмный"),
    ("объемная", "объёмная"),
    ("объемное", "объёмное"),
    ("объемные", "объёмные"),
    ("объемного", "объёмного"),
    ("объемной", "объёмной"),
    ("объемных", "объёмных"),
    ("объемным", "объёмным"),
    ("объемными", "объёмными"),
    ("объемен", "объёмен"),
    ("объемна", "объёмна"),
    ("объемно", "объёмно"),
    ("подъем", "подъём"),
    ("подъемный", "подъёмный"),
    ("подъемная", "подъёмная"),
    ("подъемное", "подъёмное"),
    ("подъемные", "подъёмные"),
    ("подъемного", "подъёмного"),
    ("подъемной", "подъёмной"),
    ("подъемных", "подъёмных"),
    ("подъемным", "подъёмным"),
    ("подъемными", "подъёмными"),
    ("акушер", "акушёр"),
    ("акушера", "акушёра"),
    ("акушеру", "акушёру"),
    ("акушером", "акушёром"),
    ("акушере", "акушёре"),
    ("акушеры", "акушёры"),
    ("акушеров", "акушёров"),
    ("акушерам", "акушёрам"),
    ("акушерами", "акушёрами"),
    ("акушерах", "акушёрах"),
    ("акушерка", "акушёрка"),
    ("акушерки", "акушёрки"),
    ("акушерке", "акушёрке"),
    ("акушерку", "акушёрку"),
    ("акушеркой", "акушёркой"),
    ("акушерок", "акушёрок"),
    ("акушерский", "акушёрский"),
    ("акушерская", "акушёрская"),
    ("акушерское", "акушёрское"),
    ("акушерские", "акушёрские"),
    ("желчь", "жёлчь"),
    ("желчи", "жёлчи"),
    ("желчью", "жёлчью"),
    ("желчный", "жёлчный"),
    ("желчная", "жёлчная"),
    ("желчное", "жёлчное"),
    ("желчные", "жёлчные"),
    ("желчного", "жёлчного"),
    ("желчной", "жёлчной"),
    ("желчных", "жёлчных"),
    ("желчным", "жёлчным"),
    ("желчными", "жёлчными"),
];

const YO_PHRASES: &[(&str, &str)] = &[
    ("все, что", "всё, что"),
    ("все что", "всё что"),
    ("все еще", "всё ещё"),
    ("все равно", "всё равно"),
    ("все же", "всё же"),
    ("все-таки", "всё-таки"),
    ("все это", "всё это"),
    ("все время", "всё время"),
];

fn replace_yo(word: &str) -> String {
    word.replace('ё', "е").replace('Ё', "Е")
}

fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    match chars.next() {
        Some(first) => {
            let mut out = String::with_capacity(word.len());
            out.push(upper(first));
            out.extend(chars);
            out
        }
        None => String::new(),
    }
}

fn add_peyo_word(map: &mut HashMap<String, String>, raw: &str) {
    let has_underscore = raw.starts_with('_');
    let word = raw.trim_start_matches('_');
    if word.is_empty() {
        return;
    }
    let key = replace_yo(word);
    map.insert(key.clone(), word.to_string());
    let first = word.chars().next().unwrap();
    let starts_lower = is_cyr(first) && first.is_lowercase();
    if !starts_lower && !has_underscore {
        map.insert(capitalize(&key), capitalize(word));
    }
}

static PEYO: LazyLock<HashMap<String, String>> = LazyLock::new(|| {
    let mut map = HashMap::new();
    for line in PEYO_SAFE.lines() {
        let raw = line.split('#').next().unwrap_or("").trim();
        if raw.is_empty() {
            continue;
        }
        if raw.contains('(') {
            let parts: Vec<&str> = raw.split(|c| c == '(' || c == ')' || c == '|').collect();
            if parts.len() > 2 {
                for part in &parts[1..parts.len() - 1] {
                    add_peyo_word(&mut map, &format!("{}{}", parts[0], part));
                }
            }
        } else {
            add_peyo_word(&mut map, raw);
        }
    }
    map
});

#[derive(Default, Deserialize)]
struct HardE {
    stems: HashMap<String, String>,
    words: HashMap<String, String>,
}

static HARD_E_DATA: LazyLock<HardE> = LazyLock::new(|| {
    let mut data: HardE = serde_json::from_str(HARD_E).unwrap_or_default();
    for map in [&mut data.stems, &mut data.words] {
        *map = map
            .iter()
            .filter_map(|(key, value)| {
                let key = key.trim().to_lowercase();
                let value = value.trim().to_lowercase();
                (!key.is_empty() && key.chars().count() == value.chars().count())
                    .then(|| (key, value))
            })
            .collect();
    }
    data
});
fn match_units(text: &str, start: usize, source: &str) -> Option<(usize, Vec<(char, bool)>)> {
    let mut index = start;
    let mut units = Vec::with_capacity(source.chars().count());
    for wanted in source.chars() {
        let current = text[index..].chars().next()?;
        if lower(current) != lower(wanted) {
            return None;
        }
        index += current.len_utf8();
        let acute = text[index..].starts_with(ACUTE);
        if acute {
            index += ACUTE.len_utf8();
        }
        units.push((current, acute));
    }
    Some((index, units))
}

fn build_replacement(target: &str, units: &[(char, bool)]) -> String {
    let target_chars: Vec<char> = target.chars().collect();
    if target_chars.len() != units.len() {
        return units.iter().map(|(c, _)| *c).collect();
    }
    let yo_stressed = target.chars().any(|c| lower(c) == 'ё');
    let mut out = String::with_capacity(target.len() + units.len());
    for (index, (original, acute)) in units.iter().enumerate() {
        let mut replacement = target_chars[index];
        if original.is_uppercase() {
            replacement = upper(replacement);
        }
        out.push(replacement);
        if *acute && !yo_stressed && lower(replacement) != 'ё' {
            out.push(ACUTE);
        }
    }
    out
}

fn apply_key(text: &str, source: &str, target: &str, prefix: bool) -> String {
    if text.is_empty() {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut index = 0usize;
    while index < text.len() {
        let previous = text[..index].chars().next_back();
        let left_ok = previous.map(|c| !is_letter(c)).unwrap_or(true);
        if left_ok {
            if let Some((end, units)) = match_units(text, index, source) {
                let next = text[end..].chars().next();
                let right_ok = prefix || next.map(|c| !is_cyr(c)).unwrap_or(true);
                if right_ok {
                    out.push_str(&build_replacement(target, &units));
                    index = end;
                    continue;
                }
            }
        }
        let current = text[index..].chars().next().unwrap();
        out.push(current);
        index += current.len_utf8();
    }
    out
}

fn substitute<'a>(text: &str, pairs: impl IntoIterator<Item = (&'a str, &'a str)>, prefix: bool) -> String {
    let mut keys: Vec<(&str, &str)> = pairs.into_iter().collect();
    keys.sort_by_key(|(source, _)| Reverse(source.chars().count()));
    let mut text = text.to_string();
    for (source, target) in keys {
        text = apply_key(&text, source, target, prefix);
    }
    text
}


fn dot_blocks_match(chars: &[char], index: usize) -> bool {
    if chars.get(index) != Some(&'.') {
        return false;
    }
    let mut next = index + 1;
    if let Some(c) = chars.get(next) {
        if is_punctuation(*c) {
            return true;
        }
    }
    let spaces_start = next;
    while matches!(chars.get(next), Some(c) if *c == ' ' || *c == '\t' || *c == '\u{00a0}') {
        next += 1;
    }
    if next == spaces_start {
        return false;
    }
    match chars.get(next) {
        Some(c) if is_low_cyr(*c) => true,
        Some(c) if is_cyr(*c) && c.is_uppercase() => {
            matches!(chars.get(next + 1), Some(c2) if is_cyr(*c2) && c2.is_uppercase())
        }
        Some(c) if is_punctuation(*c) => true,
        _ => false,
    }
}

fn is_punctuation(c: char) -> bool {
    "{}()[]|<>=\\_\"'«»„“#$^%&*+-:;.,?!".contains(c)
}

fn peyo_restore(text: &str) -> String {
    if text.is_empty() {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut index = 0usize;
    while index < chars.len() {
        let current = chars[index];
        if !is_cyr(current) {
            out.push(current);
            index += 1;
            continue;
        }
        let mut end = index + 1;
        while end < chars.len() && is_low_cyr(chars[end]) {
            end += 1;
        }
        if end - index < 2 || dot_blocks_match(&chars, end) {
            out.push(current);
            index += 1;
            continue;
        }
        let word: String = chars[index..end].iter().collect();
        out.push_str(PEYO.get(&replace_yo(&word)).unwrap_or(&word));
        index = end;
    }
    out
}

fn run(text: &str, supplemental_only: bool) -> String {
    let mut text = substitute(text, YO_PHRASES.iter().copied(), false);
    if !supplemental_only {
        text = peyo_restore(&text);
    }
    let text = substitute(&text, YO_SUPPLEMENT.iter().copied(), false);
    let words = HARD_E_DATA.words.iter().map(|(k, v)| (k.as_str(), v.as_str()));
    let stems = HARD_E_DATA.stems.iter().map(|(k, v)| (k.as_str(), v.as_str()));
    substitute(&substitute(&text, words, false), stems, true)
}

pub fn prepare(text: &str) -> String {
    run(text, false)
}

pub fn finalize(text: &str) -> String {
    run(text, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yo_supplement_and_peyo() {
        assert_eq!(
            prepare("Свекла, полет, объем, подъем, акушер, еще, ее, елка"),
            "Свёкла, полёт, объём, подъём, акушёр, ещё, её, ёлка"
        );
        assert_eq!(
            prepare("Он нашел ежа и пошел домой"),
            "Он нашёл ёжа и пошёл домой"
        );
        assert_eq!(prepare("все и всё"), "все и всё");
        assert_eq!(
            prepare("все еще и все, что нужно"),
            "всё ещё и всё, что нужно"
        );
        assert_eq!(prepare("Все, что нужно"), "Всё, что нужно");
        assert_eq!(prepare("все знают"), "все знают");
        assert_eq!(prepare("Све́кла и по́лет"), "Свёкла и полёт");
    }

    #[test]
    fn hard_e() {
        assert_eq!(
            prepare("модель модели моделью моделирование"),
            "модэль модэли модэлью модэлирование"
        );
        assert_eq!(
            prepare("Модель интернет компьютер бизнес тест"),
            "Модэль интэрнэт компьютер бизнэс тэст"
        );
        assert_eq!(prepare("МОДЕЛЬ и Модель"), "МОДЭЛЬ и Модэль");
        assert_eq!(
            prepare("кафе и кафедра; тест, тесто и тесть"),
            "кафе и кафедра; тэст, тесто и тесть"
        );
        assert_eq!(prepare("model Model MODEL"), "model Model MODEL");
    }

    #[test]
    fn acutes_and_idempotence() {
        assert_eq!(prepare("моде́ль"), "модэ́ль");
        assert_eq!(finalize("моде́ль"), "модэ́ль");
        assert_eq!(finalize("Све́кла и по́лет"), "Свёкла и полёт");
        assert_eq!(prepare(&prepare("модель")), "модэль");
    }
}

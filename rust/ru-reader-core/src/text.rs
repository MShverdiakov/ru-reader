use regex::Captures;

pub const ACUTE: char = '\u{0301}';
pub const PARAGRAPH_MARK: char = '\u{e000}';

crate::re! {
    PARAGRAPH_BREAK = r"\n\s*\n+";
    MD_NOISE = r"[*_`#]+";
    HYPERLINK = r"\[([^\]]+)\]\([^)]+\)";
    BARE_URL = r"(?i)(?:https?://|www\.)\S+";
    MULTSPACE = r"\s+";
    REPEATED_COMMA = r",(?:\s*,)+";
    COMMA_SPACE = r"\s*,\s*";
    SPACE_COMMA_AFTER_STOP = r"([.!?…])\s*,\s*";
    COMMA_BEFORE_STOP = r",\s*([.!?…])";
    HYPHEN_WORD = r"[А-Яа-яЁё\u{0301}]+(?:-[А-Яа-яЁё\u{0301}]+)+";
}

pub fn clean(text: &str) -> String {
    let text = HYPERLINK.replace_all(text, "$1");
    let text = BARE_URL.replace_all(&text, " ");
    let text = MD_NOISE.replace_all(&text, "");
    let text = text.replace('\u{00ad}', "").replace('\u{2014}', " — ");
    let text = PARAGRAPH_BREAK.replace_all(&text, PARAGRAPH_MARK.to_string());
    let text = MULTSPACE.replace_all(&text, " ");
    text.trim().to_string()
}

pub fn speakable(text: &str) -> bool {
    text.chars().any(|c| c.is_alphabetic())
}

pub fn width(text: &str) -> usize {
    text.chars().filter(|c| *c != ACUTE).count()
}

pub fn finish_sentence(text: &str) -> String {
    if text.is_empty() {
        return String::new();
    }
    let stripped = text.trim_end();
    if stripped.is_empty() {
        return text.to_string();
    }
    let tail = &text[stripped.len()..];
    let mut end = stripped.len();
    let trailing = "\"'»”’)]}";
    while end > 0 && trailing.contains(stripped[..end].chars().next_back().unwrap()) {
        end -= stripped[..end].chars().next_back().unwrap().len_utf8();
    }
    if end == 0 {
        return text.to_string();
    }
    let cut = &stripped[..end];
    let last = cut.chars().next_back().unwrap();
    if ".!?…".contains(last) {
        return text.to_string();
    }
    if ",;:—-–".contains(last) {
        let before = cut[..cut.len() - last.len_utf8()].trim_end();
        return format!("{before}.{}", &stripped[end..]) + tail;
    }
    format!("{stripped}.{tail}")
}

pub fn join_hyphens(text: &str) -> String {
    const KEEP: &[&str] = &[
        "ти-ти-эс", "эр-ти-эф", "джи-пи-ю", "си-пи-ю", "эс-ку-эль", "эл-эл-эм", "эйч-ти-ти-пи",
        "джи-ар-пи-си", "си-ай-си-ди", "риал-тайм", "квен-три-ти-ти-эс", "ар-ти-экс",
        "джи-ти-экс", "эй-эм-ди",
    ];
    const TECH_LEFT: &[&str] = &[
        "раст", "питон", "квен", "докер", "линукс", "виндоус", "гитхаб", "джейсон", "апи", "лод",
        "нод", "дотнет", "постгрес", "редис",
    ];
    HYPHEN_WORD
        .replace_all(text, |caps: &Captures<'_>| {
            let word = &caps[0];
            let plain = word.replace(ACUTE, "").to_lowercase();
            if KEEP.contains(&plain.as_str()) {
                return word.to_string();
            }
            let left = plain.split('-').next().unwrap_or("");
            if TECH_LEFT.contains(&left) {
                word.replace('-', " ")
            } else {
                word.replace('-', "")
            }
        })
        .to_string()
}

pub fn soften_parens(text: &str) -> String {
    if text.is_empty() || (!text.contains('(') && !text.contains(')')) {
        return text.to_string();
    }
    let mut depth = 0usize;
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '(' => {
                depth += 1;
                out.push_str(if depth == 1 { ", " } else { " " });
            }
            ')' => {
                depth = depth.saturating_sub(1);
                out.push(' ');
            }
            _ => out.push(ch),
        }
    }
    let out = SPACE_COMMA_AFTER_STOP.replace_all(&out, "$1 ").to_string();
    let out = COMMA_BEFORE_STOP.replace_all(&out, "$1").to_string();
    let out = COMMA_SPACE.replace_all(&out, ", ").to_string();
    let out = REPEATED_COMMA.replace_all(&out, ",").to_string();
    let out = MULTSPACE.replace_all(&out, " ").to_string();
    out.trim_matches(|c| c == ' ' || c == ',').to_string()
}

pub fn is_word_char(ch: char) -> bool {
    ('А'..='я').contains(&ch) || ch == 'Ё' || ch == 'ё' || ch == ACUTE
}

pub fn plus_to_acute(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let chars: Vec<char> = text.chars().collect();
    let mut index = 0;
    while index < chars.len() {
        if chars[index] == '+' && index + 1 < chars.len() {
            let vowel = chars[index + 1];
            if "аеёиоуыэюяАЕЁИОУЫЭЮЯ".contains(vowel) {
                out.push(vowel);
                out.push(ACUTE);
                index += 2;
                continue;
            }
        }
        out.push(chars[index]);
        index += 1;
    }
    out
}

#[derive(Clone, Debug)]
pub struct PauseOptions {
    pub dash: f32,
    pub paren: f32,
    pub long_comma_words: usize,
    pub long_comma_ms: f32,
    pub paragraph: f32,
}

pub fn split_pauses(text: &str, opts: &PauseOptions) -> Vec<(String, f32)> {
    let text = clean(text);
    if text.is_empty() {
        return Vec::new();
    }
    let chars: Vec<char> = text.chars().collect();
    let mut segments: Vec<(String, f32)> = Vec::new();
    let mut buffer = String::new();
    let mut paren_depth = 0usize;

    let words = |buf: &str| -> usize {
        if opts.long_comma_words == 0 || opts.long_comma_ms <= 0.0 {
            return 0;
        }
        buf.split(|c: char| !c.is_alphabetic())
            .filter(|w| !w.is_empty())
            .count()
    };

    fn flush(segments: &mut Vec<(String, f32)>, buffer: &mut String, pause: f32) {
        let chunk = buffer
            .trim_matches(|c: char| c == ' ' || c == ',' || c == ';' || c == ':')
            .to_string();
        buffer.clear();
        if !speakable(&chunk) {
            if let Some(last) = segments.last_mut() {
                if pause > 0.0 && pause > last.1 {
                    last.1 = pause;
                }
            }
            return;
        }
        segments.push((chunk, pause));
    }

    let mut index = 0usize;
    while index < chars.len() {
        let ch = chars[index];
        let prev = index.checked_sub(1).map(|i| chars[i]).unwrap_or(' ');
        let next = chars.get(index + 1).copied().unwrap_or(' ');
        let between_digits = prev.is_ascii_digit() && next.is_ascii_digit();
        if ch == PARAGRAPH_MARK {
            if opts.paragraph > 0.0 {
                flush(&mut segments, &mut buffer, opts.paragraph);
            } else {
                buffer.push(' ');
            }
        } else {
            match ch {
                '—' if opts.dash > 0.0 => flush(&mut segments, &mut buffer, opts.dash),
                '(' if opts.paren > 0.0 => {
                    if paren_depth == 0 {
                        flush(&mut segments, &mut buffer, opts.paren);
                    }
                    paren_depth += 1;
                }
                ')' if opts.paren > 0.0 => paren_depth = paren_depth.saturating_sub(1),
                ';' => flush(&mut segments, &mut buffer, 0.30),
                ',' if between_digits => buffer.push(ch),
                ',' if words(&buffer) > opts.long_comma_words => {
                    flush(&mut segments, &mut buffer, opts.long_comma_ms)
                }
                ':' if !between_digits => flush(&mut segments, &mut buffer, 0.25),
                '…' => flush(&mut segments, &mut buffer, 0.45),
                '.' if next == '.' && chars.get(index + 2) == Some(&'.') => {
                    flush(&mut segments, &mut buffer, 0.45);
                    index += 2;
                }
                _ => buffer.push(ch),
            }
        }
        index += 1;
    }
    flush(&mut segments, &mut buffer, 0.0);
    segments
}

fn split_sentences(text: &str, terminal: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut out: Vec<String> = Vec::new();
    let mut start = 0usize;
    for index in 0..chars.len() {
        let is_end = terminal.contains(chars[index])
            && chars.get(index + 1).map(|c| c.is_whitespace()).unwrap_or(true);
        if is_end {
            out.push(chars[start..=index].iter().collect());
            start = index + 1;
        }
    }
    out.push(chars[start..].iter().collect());
    out.into_iter()
        .map(|part| part.trim().to_string())
        .filter(|part| !part.is_empty())
        .collect()
}

fn visible_cut(text: &str, limit: usize) -> usize {
    let mut visible = 0usize;
    let mut last_space = 0usize;
    for (index, ch) in text.char_indices() {
        if ch == ACUTE {
            continue;
        }
        if ch == ' ' {
            last_space = index;
        }
        if visible == limit {
            return if last_space > 0 { last_space } else { index };
        }
        visible += 1;
    }
    text.len()
}

fn pack(sentences: Vec<String>, limit: usize, comma: bool) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut current = String::new();
    for mut sentence in sentences {
        while width(&sentence) > limit {
            let cut = visible_cut(&sentence, limit).max(1);
            let piece = sentence[..cut].trim_end().to_string();
            sentence = sentence[cut..].trim_start().to_string();
            if !current.is_empty() {
                out.push(std::mem::take(&mut current));
            }
            if !piece.is_empty() {
                out.push(piece);
            }
        }
        if current.is_empty() {
            current = sentence;
        } else if width(&current) + 1 + width(&sentence) <= limit {
            current.push(' ');
            current.push_str(&sentence);
        } else {
            out.push(std::mem::take(&mut current));
            current = sentence;
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    if comma {
        let last = out.len().saturating_sub(1);
        for piece in &mut out[..last] {
            if piece.chars().next_back().map(|c| c.is_alphanumeric()).unwrap_or(false) {
                piece.push(',');
            }
        }
    }
    out
}

pub fn chunks(text: &str, limit: usize) -> Vec<String> {
    let text = clean(text);
    if text.is_empty() {
        return Vec::new();
    }
    let sentences = split_sentences(&text, ".!?…:;").into_iter().filter(|s| speakable(s));
    pack(sentences.collect(), limit.max(1), false)
}

pub fn split_long(text: &str, limit: usize) -> Vec<String> {
    if limit == 0 || width(text) <= limit {
        return if text.is_empty() { Vec::new() } else { vec![text.to_string()] };
    }
    pack(split_sentences(text, ".!?…"), limit, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opts() -> PauseOptions {
        PauseOptions {
            dash: 0.2,
            paren: 0.35,
            long_comma_words: 12,
            long_comma_ms: 0.25,
            paragraph: 0.5,
        }
    }

    #[test]
    fn chunks_respect_width() {
        let text = "Привет, мир! Это длинное предложение для проверки нарезки текста на куски, которые модель прочитает без обрыва.";
        let parts = chunks(text, 40);
        assert!(parts.len() > 1);
        for part in &parts {
            assert!(width(part) <= 40, "{} is too wide", part);
        }
    }

    #[test]
    fn long_pieces_get_a_trailing_comma() {
        let text = "Первый длинный абзац для проверки нарезки. Второй не менее длинный абзац текста.";
        let parts = split_long(text, 30);
        assert!(parts.len() > 1);
        for part in &parts[..parts.len() - 1] {
            let last = part.chars().next_back().unwrap();
            assert!(last == ',' || ".!?…".contains(last), "{part}");
        }
        assert!(!parts[parts.len() - 1].ends_with(','));
    }

    #[test]
    fn pauses_on_dash_and_paren() {
        let parts = split_pauses("Это тест — и вставка (в скобках) закончена.", &opts());
        assert_eq!(parts.len(), 3);
        assert!((parts[0].1 - 0.2).abs() < 1e-6);
        assert!((parts[1].1 - 0.35).abs() < 1e-6);
    }

    #[test]
    fn paragraph_gets_its_own_pause() {
        let parts = split_pauses("Первый.\n\nВторой.", &opts());
        assert_eq!(parts.len(), 2);
        assert!((parts[0].1 - 0.5).abs() < 1e-6);
        assert_eq!(parts[1].0, "Второй.");
    }

    #[test]
    fn finishes_sentence() {
        assert_eq!(finish_sentence("Привет"), "Привет.");
        assert_eq!(finish_sentence("Привет,"), "Привет.");
        assert_eq!(finish_sentence("Привет!"), "Привет!");
    }
}

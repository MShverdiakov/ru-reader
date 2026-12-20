use std::sync::LazyLock;

use regex::{Captures, Regex};

use crate::numerals::{self, Case, Gender};

type Repl = fn(&Captures<'_>, &str) -> Option<String>;

fn is_cyr(c: char) -> bool {
    ('\u{0410}'..='\u{044f}').contains(&c) || c == 'Ё' || c == 'ё'
}

fn is_latin(c: char) -> bool {
    c.is_ascii_alphabetic()
}

fn is_alnum_cyr_lat(c: char) -> bool {
    is_cyr(c) || is_latin(c) || c.is_ascii_digit()
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn prev_char(text: &str, pos: usize) -> Option<char> {
    text[..pos].chars().next_back()
}

fn next_char(text: &str, pos: usize) -> Option<char> {
    text[pos..].chars().next()
}

fn floor_boundary(text: &str, mut pos: usize) -> usize {
    pos = pos.min(text.len());
    while pos > 0 && !text.is_char_boundary(pos) {
        pos -= 1;
    }
    pos
}

fn ceil_boundary(text: &str, mut pos: usize) -> usize {
    pos = pos.min(text.len());
    while pos < text.len() && !text.is_char_boundary(pos) {
        pos += 1;
    }
    pos
}

fn slice_before(text: &str, pos: usize, bytes: usize) -> &str {
    &text[floor_boundary(text, pos.saturating_sub(bytes))..pos]
}

fn slice_after(text: &str, pos: usize, bytes: usize) -> &str {
    &text[pos..ceil_boundary(text, pos.saturating_add(bytes))]
}

fn digits_of(text: &str) -> String {
    text.chars().filter(|c| c.is_ascii_digit()).collect()
}

fn without_spaces(text: &str) -> String {
    text.chars()
        .filter(|c| !matches!(c, ' ' | '\u{00a0}' | '\u{202f}'))
        .collect()
}

fn parse_int(text: &str) -> i64 {
    text.parse::<i64>().unwrap_or(0)
}

fn num(caps: &Captures<'_>, index: usize) -> Option<i64> {
    Some(parse_int(caps.get(index)?.as_str()))
}

fn prev_is_digit(text: &str, pos: usize) -> bool {
    prev_char(text, pos).map(|c| c.is_ascii_digit()).unwrap_or(false)
}

fn replace_captures(text: &str, re: &Regex, mut f: impl FnMut(&Captures<'_>, &str) -> Option<String>) -> String {
    let mut out = String::with_capacity(text.len());
    let mut last = 0usize;
    for caps in re.captures_iter(text) {
        let Some(m) = caps.get(0) else { continue };
        out.push_str(&text[last..m.start()]);
        match f(&caps, text) {
            Some(replacement) => out.push_str(&replacement),
            None => out.push_str(m.as_str()),
        }
        last = m.end();
    }
    out.push_str(&text[last..]);
    out
}

fn apply(text: &str, steps: &[(&'static LazyLock<Regex>, Repl)]) -> String {
    let mut text = text.to_string();
    for (re, f) in steps {
        text = replace_captures(&text, re, *f);
    }
    text
}

fn previous_word(text: &str, pos: usize) -> String {
    text[..pos]
        .trim_end()
        .split_whitespace()
        .last()
        .unwrap_or("")
        .to_lowercase()
}

fn last_sentence_segment(prefix: &str) -> &str {
    let chars: Vec<(usize, char)> = prefix.char_indices().collect();
    let mut cut = 0usize;
    for index in 0..chars.len().saturating_sub(1) {
        if ".!?".contains(chars[index].1) && chars[index + 1].1.is_whitespace() {
            cut = chars[index + 1].0;
        }
    }
    prefix[cut..].trim_start()
}

fn next_word(text: &str, pos: usize) -> String {
    text[pos..]
        .trim_start()
        .chars()
        .take_while(|c| is_cyr(*c) || is_latin(*c))
        .collect::<String>()
        .to_lowercase()
}

fn has_space_after(text: &str, pos: usize) -> bool {
    matches!(next_char(text, pos), Some(c) if c.is_whitespace())
}

fn boundary_after_is_alnum(text: &str, pos: usize) -> bool {
    next_char(text, pos).map(is_alnum_cyr_lat).unwrap_or(false)
}

fn boundary_before_is_alnum(text: &str, pos: usize) -> bool {
    prev_char(text, pos).map(is_alnum_cyr_lat).unwrap_or(false)
}

fn is_low_cyr(c: char) -> bool {
    ('\u{0430}'..='\u{044f}').contains(&c) || c == 'ё'
}

fn next_is_low_cyr_latin_digit(text: &str, pos: usize) -> bool {
    next_char(text, pos)
        .map(|c| is_low_cyr(c) || is_latin(c) || c.is_ascii_digit())
        .unwrap_or(false)
}

fn next_is_low_cyr(text: &str, pos: usize) -> bool {
    next_char(text, pos).map(is_low_cyr).unwrap_or(false)
}

fn prev_is_digit_dot_comma(text: &str, pos: usize) -> bool {
    prev_char(text, pos)
        .map(|c| c.is_ascii_digit() || c == '.' || c == ',')
        .unwrap_or(false)
}

fn prev_is_word_dot_comma(text: &str, pos: usize) -> bool {
    prev_char(text, pos)
        .map(|c| is_word(c) || c == '.' || c == ',')
        .unwrap_or(false)
}

const UNITS: &[(&str, Gender, &str, &str, &str)] = &[
    ("кг", Gender::M, "килограмм", "килограмма", "килограммов"),
    ("г", Gender::M, "грамм", "грамма", "граммов"),
    ("мг", Gender::M, "миллиграмм", "миллиграмма", "миллиграммов"),
    ("т", Gender::F, "тонна", "тонны", "тонн"),
    ("км", Gender::M, "километр", "километра", "километров"),
    ("м", Gender::M, "метр", "метра", "метров"),
    ("см", Gender::M, "сантиметр", "сантиметра", "сантиметров"),
    ("мм", Gender::M, "миллиметр", "миллиметра", "миллиметров"),
    ("мкм", Gender::M, "микрометр", "микрометра", "микрометров"),
    ("л", Gender::M, "литр", "литра", "литров"),
    ("мл", Gender::M, "миллилитр", "миллилитра", "миллилитров"),
    ("ч", Gender::M, "час", "часа", "часов"),
    ("мин", Gender::F, "минута", "минуты", "минут"),
    ("мс", Gender::F, "миллисекунда", "миллисекунды", "миллисекунд"),
    ("сек", Gender::F, "секунда", "секунды", "секунд"),
    ("с", Gender::F, "секунда", "секунды", "секунд"),
    ("гц", Gender::M, "герц", "герца", "герц"),
    ("кгц", Gender::M, "килогерц", "килогерца", "килогерц"),
    ("мгц", Gender::M, "мегагерц", "мегагерца", "мегагерц"),
    ("ггц", Gender::M, "гигагерц", "гигагерца", "гигагерц"),
    ("вт", Gender::M, "ватт", "ватта", "ватт"),
    ("квт", Gender::M, "киловатт", "киловатта", "киловатт"),
    ("квт·ч", Gender::M, "киловатт-час", "киловатт-часа", "киловатт-часов"),
    ("в", Gender::M, "вольт", "вольта", "вольт"),
    ("а", Gender::M, "ампер", "ампера", "ампер"),
    ("ом", Gender::M, "ом", "ома", "ом"),
    ("дб", Gender::M, "децибел", "децибела", "децибел"),
    ("байт", Gender::M, "байт", "байта", "байт"),
    ("кб", Gender::M, "килобайт", "килобайта", "килобайт"),
    ("мб", Gender::M, "мегабайт", "мегабайта", "мегабайт"),
    ("гб", Gender::M, "гигабайт", "гигабайта", "гигабайт"),
    ("тб", Gender::M, "терабайт", "терабайта", "терабайт"),
    ("шт", Gender::F, "штука", "штуки", "штук"),
    ("чел", Gender::M, "человек", "человека", "человек"),
    ("раз", Gender::M, "раз", "раза", "раз"),
    ("год", Gender::M, "год", "года", "лет"),
    ("руб", Gender::M, "рубль", "рубля", "рублей"),
    ("коп", Gender::F, "копейка", "копейки", "копеек"),
    ("%", Gender::M, "процент", "процента", "процентов"),
    ("‰", Gender::F, "промилле", "промилле", "промилле"),
    ("°c", Gender::M, "градус Цельсия", "градуса Цельсия", "градусов Цельсия"),
    ("°", Gender::M, "градус", "градуса", "градусов"),
    ("₽", Gender::M, "рубль", "рубля", "рублей"),
    ("$", Gender::M, "доллар", "доллара", "долларов"),
    ("€", Gender::M, "евро", "евро", "евро"),
    ("м²", Gender::M, "квадратный метр", "квадратного метра", "квадратных метров"),
    ("м³", Gender::M, "кубический метр", "кубического метра", "кубических метров"),
    ("км²", Gender::M, "квадратный километр", "квадратного километра", "квадратных километров"),
    ("км/ч", Gender::M, "километр в час", "километра в час", "километров в час"),
    ("м/с", Gender::M, "метр в секунду", "метра в секунду", "метров в секунду"),
    ("га", Gender::M, "гектар", "гектара", "гектаров"),
];

const TIME_UNITS: &[&str] = &["с", "сек", "мс", "мин", "ч"];

static UNIT_PATTERN: LazyLock<String> = LazyLock::new(|| {
    let mut keys: Vec<&str> = UNITS.iter().map(|unit| unit.0).collect();
    keys.sort_by_key(|key| std::cmp::Reverse(key.chars().count()));
    keys.iter()
        .map(|key| regex::escape(key))
        .collect::<Vec<_>>()
        .join("|")
});

fn lookup_unit(token: &str) -> Option<(Gender, &'static str, &'static str, &'static str)> {
    let key = token
        .trim()
        .to_lowercase()
        .replace("°с", "°c")
        .replace('º', "°");
    UNITS
        .iter()
        .find(|unit| unit.0 == key)
        .map(|unit| (unit.1, unit.2, unit.3, unit.4))
}

fn is_time_unit(token: &str) -> bool {
    TIME_UNITS.contains(&token.trim().to_lowercase().as_str())
}

fn dative_singular(few: &str) -> String {
    if let Some(stem) = few.strip_suffix('а') {
        return format!("{stem}у");
    }
    if let Some(stem) = few.strip_suffix('я') {
        return format!("{stem}ю");
    }
    if let Some(stem) = few.strip_suffix(['ы', 'и']) {
        return format!("{stem}е");
    }
    format!("{few}у")
}

fn dative_plural(many: &str) -> String {
    if many == "лет" {
        return "годам".to_string();
    }
    if let Some(stem) = many.strip_suffix("ов") {
        return format!("{stem}ам");
    }
    if let Some(stem) = many.strip_suffix("ей") {
        return format!("{stem}ям");
    }
    if let Some(stem) = many.strip_suffix("ек") {
        return format!("{stem}ейкам");
    }
    format!("{many}ам")
}

fn number_in_case(n: i64, case: Case, gender: Gender) -> String {
    match case {
        Case::Nom => numerals::number_to_words(n, gender),
        Case::Gen => numerals::genitive_to_words(n, gender),
        Case::Dat => numerals::dative_to_words(n, gender),
        _ => numerals::number_in_case(n, case, gender),
    }
}

fn quantity(num_text: &str, unit_key: &str, case: Case) -> String {
    let (gender, one, few, many) = lookup_unit(unit_key).unwrap_or((Gender::M, "", "", ""));
    let text = without_spaces(num_text);
    if text.contains('.') || text.contains(',') {
        let compact = text.replace('.', ",");
        let (whole, frac) = compact.split_once(',').unwrap_or((compact.as_str(), ""));
        if is_time_unit(unit_key) && (whole.is_empty() || whole == "0") && frac.chars().all(|c| c.is_ascii_digit()) {
            return format!("ноль {} {many}", numerals::digits_to_words(frac)).trim().to_string();
        }
        if is_time_unit(unit_key) && compact == "1,5" {
            return format!("полторы {few}").trim().to_string();
        }
        if compact == "1,5" || compact == "+1,5" {
            let half = if gender == Gender::F { "полторы" } else { "полтора" };
            return format!("{half} {few}").trim().to_string();
        }
        return format!("{} {few}", numerals::decimal_to_words(&text, case))
            .trim()
            .to_string();
    }
    let n = parse_int(&text);
    let one_like = n % 10 == 1 && n % 100 != 11;
    if case == Case::Gen {
        let form = if one_like { few } else { many };
        return format!("{} {form}", numerals::genitive_to_words(n, gender))
            .trim()
            .to_string();
    }
    if case == Case::Dat {
        let form = if one_like {
            dative_singular(few)
        } else {
            dative_plural(many)
        };
        return format!("{} {form}", numerals::dative_to_words(n, gender))
            .trim()
            .to_string();
    }
    format!(
        "{} {}",
        numerals::number_to_words(n, gender),
        numerals::plural(n, (one, few, many))
    )
    .trim()
    .to_string()
}

fn fraction_words(numerator: i64, denominator: i64, case: Case) -> String {
    if denominator < 2 {
        return String::new();
    }
    let denominator = numerals::fraction_denominator(denominator as u64, numerator as u64, case);
    if case == Case::Gen {
        return format!("{} {denominator}", numerals::genitive_to_words(numerator, Gender::F));
    }
    format!(
        "{} {denominator}",
        numerals::number_to_words(numerator, Gender::F)
    )
}

fn number_case(text: &str, position: usize) -> Case {
    let start = floor_boundary(text, position.saturating_sub(64));
    let prefix = last_sentence_segment(&text[start..position]);
    if GEN_PHRASES.is_match(prefix) {
        return Case::Gen;
    }
    let word = LAST_WORD
        .captures(prefix)
        .and_then(|caps| caps.get(1))
        .map(|m| m.as_str().to_lowercase())
        .unwrap_or_default();
    match word.as_str() {
        "от" | "до" | "около" | "более" | "менее" | "свыше" | "порядка" | "из" | "без" | "для"
        | "после" | "больше" | "меньше" | "старше" | "моложе" | "выше" | "ниже" | "вне"
        | "среди" | "возле" | "близ" | "напротив" | "кроме" | "вокруг" => Case::Gen,
        "к" | "ко" => Case::Dat,
        _ => Case::Nom,
    }
}

const DEC_NUM: &str = r"-?\d+(?:[ \u{a0}]\d{3})*(?:[.,]\d+)?";
const DASH: &str = "–—-";
const YEAR_WORDS: &str = r"годами|годах|годам|годов|годы|году|годе|года|год|гг\.?|г\.?";
const SUFFIXES: &str = "ыми|ому|ого|ой|ом|ою|ых|ым|ую|ые|ая|ое|ье|ья|ий|ый|го|му|м|х|ю|я|е|и|й";
const STEMS: &str = "процентн|градусн|летн|лети|этажн|комнатн|кратн|километров|миллиметров|сантиметров|дециметров|метров|тонн|литров|граммов|минутн|часов|дневн|недельн|месячн|годовал|разрядн|местн|символьн|битн|ядерн|канальн|осн|балльн|ваттн|тактн|фазн|дюймов|секундн|рублёв|рублев|копеечн|долларов";
const MONTHS: &str = "января|февраля|марта|апреля|мая|июня|июля|августа|сентября|октября|ноября|декабря";

crate::re! {
    GEN_PHRASES = r"(?i)(?:^|\s)(?:в\s+течение|в\s+продолжение|в\s+связи\s+с|по\s+сравнению\s+с|в\s+зависимости\s+от|не\s+более|не\s+менее|более\s+чем|менее\s+чем|больше\s+чем|меньше\s+чем)\s*$";
    LAST_WORD = r"([А-Яа-яЁёA-Za-z]+)\s*$";
    PHONE = r"(\+7|8)[\s\-]*\(?\d{3}\)?[\s\-]*\d{3}[\s\-]*\d{2}[\s\-]*\d{2}";
    DATE_DMY = r"(\d{1,2})\.(\d{1,2})\.(\d{4})(?:\s*г(?:ода|оду|\.)?)?";
    DATE_ISO = r"(\d{4})-(\d{1,2})-(\d{1,2})(?:\s*г(?:ода|оду|\.)?)?";
    DATE_TEXT = &format!(r"(?i)(\d{{1,2}})\s+({MONTHS})(?:\s+(\d{{4}})(?:\s*({YEAR_WORDS}))?)?");
    TIME = r"(\d{1,2}):(\d{2})(?::(\d{2}))?";
    YEAR = &format!(r"(?i)(\d{{4}})\s*({YEAR_WORDS})");
    YEAR_RANGE = &format!(r"(\d{{4}})\s*[{DASH}]\s*(\d{{4}})");
    YEAR_SPAN = &format!(r"(?i)(с|со)\s+(\d{{4}})\s+(по|до)\s+(\d{{4}})(?:\s+({YEAR_WORDS}))?");
    YEAR_IN_RANGE = &format!(r"(?i)(в|во)\s+(\d{{4}})\s*[{DASH}]\s*(\d{{4}})(?:\s+({YEAR_WORDS}))?");
    ORDINAL_RANGE = &format!(r"(?i)(\d+)\s*[-–]\s*(\d+)-?({SUFFIXES})");
    ORDINAL_SUFFIX = &format!(r"(?i)(\d{{1,3}}(?:[ \u{{a0}}\u{{202f}}]\d{{3}})+|\d+)-?({SUFFIXES})");
    COMPOUND_NUM = &format!(r"(?i)(\d+)\s*[-–—]\s*({STEMS})([А-Яа-яЁё]*)");
    SHORT_GEN = r"(?i)(\d+)\s*[-–—]\s*(х|ти)\s+([А-Яа-яЁё][А-Яа-яЁё-]*)";
    SHORT_VULGAR = r"(?i)(\d+)\s*[-–—]\s*(ть|ти)";
    PERCENT_ADJ = &format!(r"(?i)(\d+)\s*%\s*-\s*н?({SUFFIXES})");
    MULTIPLIER = &format!(r"(?i)({DEC_NUM})\s*(тыс|млн|млрд|трлн)\.?");
    RANGE = &format!(r"(?i)({DEC_NUM})\s*[{DASH}]\s*({DEC_NUM})\s*({})?", UNIT_PATTERN.as_str());
    RANGE_TIMES = &format!(r"(?i)({DEC_NUM})\s*[{DASH}]\s*({DEC_NUM})\s+(разов|раза|раз)");
    FROM_TO = &format!(r"(?i)(от|с)\s+({DEC_NUM})\s+(до|по)\s+({DEC_NUM})(?:\s*({}))?", UNIT_PATTERN.as_str());
    CURRENCY_PREFIX = &format!(r"([$€₽])\s*({DEC_NUM})");
    NUMBER_UNIT = &format!(r"(?i)({DEC_NUM})\s*({})", UNIT_PATTERN.as_str());
    THOUSANDS_SPACE = r"(\d{1,3}(?:[ \u{a0}]\d{3})+)(?:([.,]\d+))?";
    THOUSANDS_COMMA = r"(\d{1,3}(?:,\d{3})+)";
    THOUSANDS_DOT = r"(\d{1,3}(?:\.\d{3}){2,})";
    FRACTION = r"(\d{1,3})/(\d{1,3})";
    FRACTION_UNIT = &format!(r"(?i)(\d{{1,3}})/(\d{{1,3}})\s*({})", UNIT_PATTERN.as_str());
    VERSION = r"(?i)v\s*(\d+(?:[.,]\d+)+)";
    VERSION_WORD = r"(?i)(python|питон|cuda|куда|qwen|квен|windows|виндоус|linux|линукс|node|нод|rust|раст|java|джава|driver|драйвер|версия)\s*(\d+)[.,](\d+)";
    DOTTED = r"(\d+(?:\.\d+){2,})";
    DECIMAL = r"(-?\d+[.,]\d+)";
    HALF = r"(?i)(1[.,]5)\s+([А-Яа-яЁё][А-Яа-яЁё-]*)";
    INTEGER = r"(-?\d+)";
    COLLECTIVE = r"(?i)(\d+)\s+(суток|сутки|саней|ножниц|брюк|очков|щипцов|грабель)";
    UNIT_RE = &format!(r"(?i)(-?\d+(?:[.,]\d+)?)\s*({})", UNIT_PATTERN.as_str());
    DECIMAL_DOT = r"(\d+)\.(\d+)";
    GROUPED_THOUSANDS = r"(\d{1,3})((?:[ \u{a0}\u{202f}]\d{3})+)";
    RANGE_AROUND_BEFORE = r"\d\s*[-–—]\s*$";
    RANGE_AROUND_AFTER = r"^\s*[-–—]\s*\d";
    UNIT_GUARD_BEFORE = r"\d[ \u{a0}\u{202f}]\d{0,3}$";
    MULTIPLY_SIGN = r"(\d)\s*×\s*";
    ARROW_APPROX = r"→\s*~";
    COMPARE_SPACED = &format!(r"(^|\s)([<>])\s*({DEC_NUM})");
    COMPARE_ATTACHED = &format!(r"([A-Za-zА-Яа-яЁё0-9])([<>])\s*({DEC_NUM})");
    WORD_TAIL = r"^\s+([А-Яа-яЁё][А-Яа-яЁё-]*)";
}

fn prep_case(word: &str) -> Option<Case> {
    match word {
        "с" | "со" | "от" | "до" => Some(Case::Gen),
        "к" | "ко" => Some(Case::Dat),
        _ => None,
    }
}

fn date_words(day: i64, month: i64, year: i64, day_case: Case) -> String {
    format!(
        "{} {} {} года",
        numerals::ordinal_to_words(day, day_case, Gender::N),
        MONTHS.split('|').nth((month - 1) as usize).unwrap_or(""),
        numerals::ordinal_to_words(year, Case::Gen, Gender::M)
    )
}

fn repl_date(caps: &Captures<'_>, text: &str, iso: bool) -> Option<String> {
    let m = caps.get(0)?;
    let (day, month, year) = if iso {
        (num(caps, 3)?, num(caps, 2)?, num(caps, 1)?)
    } else {
        (num(caps, 1)?, num(caps, 2)?, num(caps, 3)?)
    };
    if prev_is_digit(text, m.start())
        || next_is_low_cyr_latin_digit(text, m.end())
        || !(1..=31).contains(&day)
        || !(1..=12).contains(&month)
        || (!iso && !(1000..=2999).contains(&year))
    {
        return None;
    }
    Some(date_words(
        day,
        month,
        year,
        prep_case(&previous_word(text, m.start())).unwrap_or(Case::Nom),
    ))
}

fn repl_date_text(caps: &Captures<'_>, text: &str) -> Option<String> {
    let m = caps.get(0)?;
    if prev_is_digit(text, m.start()) || next_is_low_cyr(text, m.end()) {
        return None;
    }
    let day = num(caps, 1)?;
    if !(1..=31).contains(&day) {
        return None;
    }
    let start = m.start();
    let word = previous_word(text, start);
    let case = prep_case(&word).unwrap_or_else(|| number_case(text, start));
    let day_case = if matches!(case, Case::Gen | Case::Dat) { case } else { Case::Nom };
    let mut out = format!(
        "{} {}",
        numerals::ordinal_to_words(day, day_case, Gender::N),
        caps.get(2)?.as_str().to_lowercase()
    );
    if let Some(year_match) = caps.get(3) {
        let (year_case, tail) = match caps.get(4).map(|m| m.as_str().to_lowercase()).as_deref() {
            Some("году") => (Case::Prep, "году"),
            Some("годе") => (Case::Prep, "годе"),
            Some("год") => (Case::Acc, "год"),
            _ => (Case::Gen, "года"),
        };
        out.push_str(&format!(
            " {} {tail}",
            numerals::ordinal_to_words(parse_int(year_match.as_str()), year_case, Gender::M)
        ));
    }
    Some(out)
}

fn repl_year(caps: &Captures<'_>, text: &str) -> Option<String> {
    let m = caps.get(0)?;
    if prev_is_digit(text, m.start()) || next_is_low_cyr_latin_digit(text, m.end()) {
        return None;
    }
    let year = num(caps, 1)?;
    let word = previous_word(text, m.start());
    let in_list = |list: &[&str]| list.contains(&word.as_str());
    let (case, gender, tail) = match caps.get(2)?.as_str().to_lowercase().as_str() {
        "году" => (if in_list(&["к", "ко"]) { Case::Dat } else { Case::Prep }, Gender::M, "году"),
        "годе" => (Case::Prep, Gender::M, "годе"),
        "года" => (Case::Gen, Gender::M, "года"),
        "годов" => (Case::Gen, Gender::P, "годов"),
        "годы" | "гг" | "гг." => (Case::Nom, Gender::P, "годы"),
        "годах" => (Case::Prep, Gender::P, "годах"),
        "г" | "г." => {
            if !(1500..=2999).contains(&year) {
                return None;
            }
            if in_list(&["в", "во", "о", "об"]) {
                (Case::Prep, Gender::M, "году")
            } else {
                (Case::Nom, Gender::M, "год")
            }
        }
        _ => (Case::Nom, Gender::M, "год"),
    };
    Some(format!(
        "{} {tail}",
        numerals::ordinal_to_words(year, case, gender)
    ))
}

fn year_pair(
    caps: &Captures<'_>,
    a: usize,
    b: usize,
    case_a: Case,
    case_b: Case,
) -> Option<(String, String)> {
    let (first, second) = (num(caps, a)?, num(caps, b)?);
    if (1500..=2999).contains(&first) && (1500..=2999).contains(&second) {
        Some((
            numerals::ordinal_to_words(first, case_a, Gender::M),
            numerals::ordinal_to_words(second, case_b, Gender::M),
        ))
    } else {
        None
    }
}

fn repl_year_span(caps: &Captures<'_>) -> Option<String> {
    let (first, second) = year_pair(caps, 2, 4, Case::Gen, Case::Acc)?;
    let mut out = format!("{} {first} {} {second}", caps.get(1)?.as_str(), caps.get(3)?.as_str());
    if let Some(word) = caps.get(5) {
        out.push(' ');
        out.push_str(word.as_str());
    }
    Some(out)
}

fn repl_year_in_range(caps: &Captures<'_>) -> Option<String> {
    let (first, second) = year_pair(caps, 2, 3, Case::Prep, Case::Prep)?;
    let mut out = format!("{} {first} — {second}", caps.get(1)?.as_str());
    if let Some(word) = caps.get(4) {
        out.push(' ');
        out.push_str(word.as_str());
    }
    Some(out)
}

fn repl_year_range(caps: &Captures<'_>) -> Option<String> {
    let (first, second) = year_pair(caps, 1, 2, Case::Gen, Case::Acc)?;
    Some(format!("с {first} по {second}"))
}

fn repl_time(caps: &Captures<'_>) -> Option<String> {
    let hour = num(caps, 1)?;
    let minute = num(caps, 2)?;
    if hour > 23 || minute > 59 {
        return None;
    }
    let mut words = vec![numerals::number_to_words(hour, Gender::M)];
    match minute {
        0 => words.extend(["ноль", "ноль"].map(str::to_string)),
        1..=9 => {
            words.push("ноль".into());
            words.push(numerals::number_to_words(minute, Gender::M));
        }
        _ => words.push(numerals::number_to_words(minute, Gender::M)),
    }
    if let Some(second) = caps.get(3) {
        let second = parse_int(second.as_str());
        if second > 59 {
            return None;
        }
        words.push(numerals::number_to_words(second, Gender::M));
    }
    Some(words.join(" "))
}

fn repl_phone(caps: &Captures<'_>, text: &str) -> Option<String> {
    let m = caps.get(0)?;
    if prev_char(text, m.start()).map(|c| c.is_ascii_digit() || c == '+').unwrap_or(false)
        || next_char(text, m.end()).map(|c| c.is_ascii_digit()).unwrap_or(false)
    {
        return None;
    }
    let digits = digits_of(m.as_str());
    let mut rest = digits.as_str();
    let mut words = Vec::new();
    if let Some(tail) = rest.strip_prefix('7') {
        words.push("плюс семь".to_string());
        rest = tail;
    } else {
        let first = rest.chars().next()?;
        words.push(numerals::number_to_words(first.to_digit(10)? as i64, Gender::M));
        rest = &rest[first.len_utf8()..];
    }
    for size in [3usize, 3, 2, 2] {
        if rest.is_empty() {
            break;
        }
        let (chunk, tail) = rest.split_at(size.min(rest.len()));
        words.push(numerals::number_to_words(parse_int(chunk), Gender::M));
        rest = tail;
    }
    Some(words.join(" "))
}

fn suffix_case(suffix: &str) -> (Case, Gender) {
    match suffix {
        "й" | "ый" | "ий" => (Case::Nom, Gender::M),
        "я" | "ая" | "ья" => (Case::Nom, Gender::F),
        "е" | "ое" | "ье" => (Case::Nom, Gender::N),
        "го" => (Case::Gen, Gender::M),
        "му" => (Case::Dat, Gender::M),
        "м" | "ом" => (Case::Prep, Gender::M),
        "х" | "ых" => (Case::Gen, Gender::P),
        "ю" => (Case::Acc, Gender::F),
        "ой" => (Case::Ins, Gender::F),
        "ые" => (Case::Nom, Gender::P),
        "ым" => (Case::Dat, Gender::P),
        "ыми" => (Case::Ins, Gender::P),
        "ую" => (Case::Acc, Gender::F),
        "ому" => (Case::Dat, Gender::M),
        "ою" => (Case::Ins, Gender::F),
        "и" => (Case::Nom, Gender::P),
        _ => (Case::Nom, Gender::M),
    }
}

fn repl_ordinal_range(caps: &Captures<'_>, text: &str) -> Option<String> {
    let m = caps.get(0)?;
    if prev_is_digit_dot_comma(text, m.start()) || next_is_low_cyr(text, m.end()) {
        return None;
    }
    let (case, gender) = suffix_case(&caps.get(3)?.as_str().to_lowercase());
    Some(format!(
        "{}-{}",
        numerals::ordinal_to_words(num(caps, 1)?, case, gender),
        numerals::ordinal_to_words(num(caps, 2)?, case, gender)
    ))
}

fn repl_ordinal_suffix(caps: &Captures<'_>, text: &str) -> Option<String> {
    let m = caps.get(0)?;
    if prev_is_digit_dot_comma(text, m.start()) || next_is_low_cyr(text, m.end()) {
        return None;
    }
    let number = parse_int(&digits_of(&caps[1]));
    let suffix = caps.get(2)?.as_str().to_lowercase();
    let word = WORD_TAIL
        .captures(&text[m.end()..])
        .and_then(|caps| caps.get(1))
        .map(|m| m.as_str().to_lowercase())
        .unwrap_or_default();
    let (case, gender) = match (word.starts_with("год"), suffix.as_str()) {
        (true, "е" | "ые") => (Case::Nom, Gender::P),
        (true, "м") if word.starts_with("годам") => (Case::Dat, Gender::P),
        (true, "м") => (Case::Prep, Gender::M),
        (true, "х") => (Case::Gen, Gender::P),
        (true, "ым") => (Case::Dat, Gender::P),
        (true, "ыми") => (Case::Ins, Gender::P),
        (false, "е") if number >= 1000 && number % 10 == 0 => (Case::Nom, Gender::P),
        _ => suffix_case(&suffix),
    };
    Some(numerals::ordinal_to_words(number, case, gender))
}

fn repl_compound(caps: &Captures<'_>) -> Option<String> {
    Some(format!(
        "{}{}{}",
        numerals::combining_prefix(num(caps, 1)?.max(0) as u64),
        &caps[2],
        &caps[3]
    ))
}

const ADJECTIVE_ENDINGS: &[&str] = &[
    "ая", "яя", "ый", "ий", "ой", "ое", "ее", "ые", "ие", "ого", "его",
    "ому", "ему", "ым", "им", "ых", "их", "ыми", "ими", "ую", "юю", "ом",
    "ем", "ей",
];

fn repl_short_gen(caps: &Captures<'_>) -> Option<String> {
    let number = num(caps, 1)?;
    let word = &caps[3];
    let lower = word.to_lowercase();
    if lower.starts_with("год") {
        return None;
    }
    if ADJECTIVE_ENDINGS.iter().any(|ending| lower.ends_with(ending)) {
        return Some(format!(
            "{}{word}",
            numerals::combining_prefix(number.max(0) as u64)
        ));
    }
    Some(format!(
        "{} {word}",
        numerals::genitive_to_words(number, Gender::M)
    ))
}

fn repl_short_vulgar(caps: &Captures<'_>) -> Option<String> {
    let case = if caps.get(2)?.as_str().to_lowercase() == "ти" {
        Case::Gen
    } else {
        Case::Nom
    };
    Some(number_in_case(num(caps, 1)?, case, Gender::M))
}

const PERCENT_ENDINGS: &[(&str, &str)] = &[
    ("й", "ый"),
    ("го", "ого"),
    ("му", "ому"),
    ("м", "ом"),
    ("х", "ых"),
    ("ю", "ую"),
    ("я", "ая"),
    ("е", "ое"),
    ("и", "ие"),
];

fn repl_percent_adj(caps: &Captures<'_>, text: &str) -> Option<String> {
    let m = caps.get(0)?;
    if prev_is_digit(text, m.start()) || next_is_low_cyr(text, m.end()) {
        return None;
    }
    let ending = caps.get(2)?.as_str().to_lowercase();
    let ending = PERCENT_ENDINGS
        .iter()
        .find(|(key, _)| *key == ending)
        .map(|(_, value)| *value)
        .unwrap_or(ending.as_str());
    Some(format!(
        "{}процентн{ending}",
        numerals::combining_prefix(num(caps, 1)?.max(0) as u64)
    ))
}

fn end_words(raw: &str, case: Case) -> String {
    if raw.trim_start_matches('-').chars().all(|c| c.is_ascii_digit()) {
        match case {
            Case::Gen => numerals::genitive_to_words(parse_int(raw), Gender::M),
            _ => numerals::number_to_words(parse_int(raw), Gender::M),
        }
    } else {
        numerals::decimal_to_words(raw, case)
    }
}

fn repl_from_to(caps: &Captures<'_>, text: &str, spell: bool) -> Option<String> {
    let m = caps.get(0)?;
    if prev_char(text, m.start()).map(is_word).unwrap_or(false)
        || boundary_after_is_alnum(text, m.end())
    {
        return None;
    }
    let unit = caps
        .get(5)
        .and_then(|unit| lookup_unit(unit.as_str()))
        .map(|unit| unit.3);
    if !spell {
        return Some(format!("{} {} {} {} {}", &caps[1], &caps[2], &caps[3], &caps[4], unit?));
    }
    let right_case = if caps[3].to_lowercase() == "до" {
        Case::Gen
    } else {
        Case::Nom
    };
    let mut out = format!(
        "{} {} {} {}",
        &caps[1],
        end_words(&without_spaces(&caps[2]), Case::Gen),
        &caps[3],
        end_words(&without_spaces(&caps[4]), right_case)
    );
    if let Some(many) = unit {
        out.push(' ');
        out.push_str(many);
    }
    Some(out)
}

fn repl_multiplier(caps: &Captures<'_>, text: &str) -> Option<String> {
    let m = caps.get(0)?;
    if prev_is_digit_dot_comma(text, m.start()) || next_is_low_cyr_latin_digit(text, m.end()) {
        return None;
    }
    let value = without_spaces(&caps[1]);
    let (one, few, many, gender) = match caps.get(2)?.as_str().to_lowercase().as_str() {
        "тыс" => ("тысяча", "тысячи", "тысяч", Gender::F),
        "млн" => ("миллион", "миллиона", "миллионов", Gender::M),
        "млрд" => ("миллиард", "миллиарда", "миллиардов", Gender::M),
        _ => ("триллион", "триллиона", "триллионов", Gender::M),
    };
    let n = parse_int(&value);
    let case = number_case(text, m.start());
    if value.contains('.') || value.contains(',') {
        if let Some((whole, frac)) = value.replace(',', ".").split_once('.') {
            if frac == "5" && whole == "1" {
                return Some(format!("{} {few}", if gender == Gender::F { "полторы" } else { "полтора" }));
            }
        }
        return Some(format!(
            "{} {few}",
            numerals::decimal_to_words(&value, case)
        ));
    }
    if case == Case::Gen {
        let form = if n % 10 == 1 && n % 100 != 11 { few } else { many };
        return Some(format!("{} {form}", numerals::genitive_to_words(n, gender)));
    }
    Some(format!(
        "{} {}",
        number_in_case(n, case, gender),
        numerals::plural(n, (one, few, many))
    ))
}

fn repl_range(caps: &Captures<'_>, text: &str, times: bool) -> Option<String> {
    let m = caps.get(0)?;
    let after = next_char(text, m.end());
    if prev_is_word_dot_comma(text, m.start())
        || after
            .map(|c| if times { is_word(c) } else { is_alnum_cyr_lat(c) })
            .unwrap_or(false)
    {
        return None;
    }
    let end = |index: usize| end_words(&without_spaces(&caps[index]), Case::Gen);
    let mut out = format!("от {} до {}", end(1), end(2));
    if times {
        out.push_str(" раз");
    } else if let Some(many) = caps.get(3).and_then(|unit| lookup_unit(unit.as_str())).map(|unit| unit.3) {
        out.push(' ');
        out.push_str(many);
    }
    Some(out)
}

fn repl_currency(caps: &Captures<'_>, text: &str) -> Option<String> {
    Some(quantity(
        &caps[2],
        &caps[1],
        number_case(text, caps.get(0)?.start()),
    ))
}

const GUARDS: &[&str] = &[
    "половин", "лишн", "небольш", "чем", "тем", "этим", "этой", "ним",
    "ней", "ними", "тех", "начала", "учёт", "учет", "помощ", "цель",
    "услови", "одной", "двумя", "тремя",
];

fn unit_quantity(caps: &Captures<'_>, text: &str, strict: bool) -> Option<String> {
    let m = caps.get(0)?;
    let start = m.start();
    let end = m.end();
    if prev_char(text, start)
        .map(|c| is_cyr(c) || is_latin(c) || c.is_ascii_digit() || c == '.' || c == ',')
        .unwrap_or(false)
        || boundary_after_is_alnum(text, end)
    {
        return None;
    }
    if has_space_after(text, end) {
        let word = next_word(text, end);
        if GUARDS.iter().any(|guard| word.starts_with(guard)) {
            return None;
        }
    }
    if strict
        && (RANGE_AROUND_BEFORE.is_match(slice_before(text, start, 4))
            || RANGE_AROUND_AFTER.is_match(slice_after(text, end, 4))
            || UNIT_GUARD_BEFORE.is_match(slice_before(text, start, 8)))
    {
        return None;
    }
    Some(quantity(
        &caps[1],
        &caps[2],
        number_case(text, start),
    ))
}

fn repl_thousands(caps: &Captures<'_>, text: &str) -> Option<String> {
    let m = caps.get(0)?;
    if prev_is_digit_dot_comma(text, m.start())
        || next_char(text, m.end()).map(|c| c.is_ascii_digit()).unwrap_or(false)
    {
        return None;
    }
    let digits = digits_of(&caps[1]);
    Some(match caps.get(2) {
        Some(frac) => numerals::decimal_to_words(
            &format!(
                "{digits},{}",
                frac.as_str().trim_start_matches(['.', ','])
            ),
            Case::Nom,
        ),
        None => numerals::number_to_words(parse_int(&digits), Gender::M),
    })
}

fn repl_fraction(caps: &Captures<'_>, text: &str, unit: bool) -> Option<String> {
    let m = caps.get(0)?;
    let near = |c: char| c.is_ascii_digit() || c == '.' || c == ',' || c == '/';
    if prev_char(text, m.start()).map(near).unwrap_or(false)
        || next_char(text, m.end())
            .map(|c| if unit { is_alnum_cyr_lat(c) } else { near(c) })
            .unwrap_or(false)
    {
        return None;
    }
    let denominator = num(caps, 2)?;
    if denominator < 2 {
        return None;
    }
    let words = fraction_words(num(caps, 1)?, denominator, number_case(text, m.start()));
    let few = if unit {
        caps.get(3)
            .and_then(|unit| lookup_unit(unit.as_str()))
            .map(|unit| unit.2)
            .unwrap_or("")
    } else {
        ""
    };
    Some(format!("{words} {few}").trim().to_string())
}

fn dotted_words(raw: &str) -> String {
    raw.replace(',', ".")
        .split('.')
        .map(|part| numerals::number_to_words(parse_int(part), Gender::M))
        .collect::<Vec<_>>()
        .join(" точка ")
}

fn repl_version(caps: &Captures<'_>, text: &str) -> Option<String> {
    let m = caps.get(0)?;
    if prev_char(text, m.start()).map(is_alnum_cyr_lat).unwrap_or(false)
        || next_char(text, m.end())
            .map(|c| c.is_ascii_digit() || c == '.' || c == ',')
            .unwrap_or(false)
    {
        return None;
    }
    Some(format!("версия {}", dotted_words(&caps[1])))
}

fn repl_version_word(caps: &Captures<'_>, text: &str) -> Option<String> {
    let m = caps.get(0)?;
    let after = next_char(text, m.end());
    if prev_char(text, m.start()).map(is_alnum_cyr_lat).unwrap_or(false)
        || after.map(|c| c.is_ascii_digit()).unwrap_or(false)
        || matches!(after, Some('.' | ','))
            && next_char(text, m.end() + 1)
                .map(|c| c.is_ascii_digit())
                .unwrap_or(false)
    {
        return None;
    }
    Some(format!(
        "{} {}",
        &caps[1],
        dotted_words(&format!("{}.{}", &caps[2], &caps[3]))
    ))
}

fn repl_dotted(caps: &Captures<'_>, text: &str) -> Option<String> {
    let m = caps.get(0)?;
    let near = |c: char| c.is_ascii_digit() || c == '.';
    if prev_char(text, m.start()).map(near).unwrap_or(false)
        || next_char(text, m.end()).map(near).unwrap_or(false)
    {
        return None;
    }
    Some(dotted_words(&caps[1]))
}

const HALF_FEMININE: &[&str] = &[
    "недел", "минут", "секунд", "тонн", "копе", "тысяч", "сотн", "дол",
    "страниц", "част", "половин", "ложк", "бутылк", "пачк", "плитк",
    "штук", "акци", "смен", "норм", "порц", "верст", "сажен",
];

fn repl_half(caps: &Captures<'_>, text: &str) -> Option<String> {
    let m = caps.get(0)?;
    if prev_is_digit_dot_comma(text, m.start()) {
        return None;
    }
    let word = &caps[2];
    let half = if HALF_FEMININE.iter().any(|stem| word.to_lowercase().starts_with(stem)) {
        "полторы"
    } else {
        "полтора"
    };
    Some(format!("{half} {word}"))
}

fn repl_decimal(caps: &Captures<'_>, text: &str) -> Option<String> {
    let m = caps.get(0)?;
    if prev_is_digit_dot_comma(text, m.start())
        || next_char(text, m.end()).map(is_alnum_cyr_lat).unwrap_or(false)
    {
        return None;
    }
    Some(numerals::decimal_to_words(
        &caps[1],
        number_case(text, m.start()),
    ))
}

fn guess_gender(word: &str, number: i64) -> Gender {
    let lower = word.to_lowercase();
    let lower = lower.trim_matches(|c: char| ".,;:!?()«»\"'".contains(c));
    if !lower.chars().any(is_cyr) {
        return Gender::M;
    }
    let last = number % 10;
    if (2..=4).contains(&last) {
        return match lower.chars().next_back() {
            Some('и' | 'ы') => Gender::F,
            Some('а' | 'я') => Gender::N,
            _ => Gender::M,
        };
    }
    match () {
        _ if lower.ends_with("мя") => Gender::M,
        _ if lower.ends_with('а') || lower.ends_with('я') => Gender::F,
        _ if lower.ends_with("ие") => Gender::M,
        _ if lower.ends_with('о') || lower.ends_with('е') => Gender::N,
        _ => Gender::M,
    }
}

fn repl_collective(caps: &Captures<'_>, text: &str) -> Option<String> {
    let m = caps.get(0)?;
    if prev_is_digit_dot_comma(text, m.start())
        || next_char(text, m.end()).map(is_word).unwrap_or(false)
    {
        return None;
    }
    let number = num(caps, 1)?;
    let gender = if (2..=4).contains(&(number % 10)) && !(11..=14).contains(&(number % 100)) {
        Gender::P
    } else {
        Gender::M
    };
    Some(format!(
        "{} {}",
        numerals::number_to_words(number, gender),
        &caps[2]
    ))
}

fn repl_integer(caps: &Captures<'_>, text: &str) -> Option<String> {
    let m = caps.get(0)?;
    let after = next_char(text, m.end());
    if boundary_before_is_alnum(text, m.start())
        || prev_char(text, m.start()).map(|c| c == '.' || c == ',').unwrap_or(false)
        || after.map(is_alnum_cyr_lat).unwrap_or(false)
        || matches!(after, Some('.' | ','))
            && next_char(text, m.end() + 1)
                .map(|c| c.is_ascii_digit())
                .unwrap_or(false)
    {
        return None;
    }
    let raw = &caps[1];
    let digits = raw.trim_start_matches('-');
    let words = if digits.len() >= 10 || (digits.len() > 1 && digits.starts_with('0')) {
        numerals::digits_to_words(digits)
    } else {
        let number = parse_int(digits);
        let gender = WORD_TAIL
            .captures(&text[m.end()..])
            .and_then(|caps| caps.get(1))
            .map(|word| guess_gender(word.as_str(), number))
            .filter(|_| (1..=4).contains(&(number % 10)))
            .unwrap_or(Gender::M);
        number_in_case(number, number_case(text, m.start()), gender)
    };
    Some(if raw.starts_with('-') {
        format!("минус {words}")
    } else {
        words
    })
}

fn comparison_words(raw: &str, kind: &str) -> String {
    let compact = without_spaces(raw);
    if compact.contains(',') || compact.contains('.') {
        return format!("{kind} чем {}", numerals::decimal_to_words(&compact, Case::Nom));
    }
    let number = parse_int(&compact);
    if number < 0 {
        format!("{kind} чем {}", numerals::genitive_to_words(number, Gender::M))
    } else {
        format!("{kind} {}", numerals::genitive_to_words(number, Gender::M))
    }
}

fn normalize_comparisons(text: &str) -> String {
    let words = |caps: &Captures<'_>, gap: &str| -> Option<String> {
        let kind = if &caps[2] == "<" { "меньше" } else { "больше" };
        Some(format!(
            "{}{gap}{}",
            &caps[1],
            comparison_words(&caps[3], kind)
        ))
    };
    let text = replace_captures(text, &COMPARE_SPACED, |caps, _| words(caps, ""));
    replace_captures(&text, &COMPARE_ATTACHED, |caps, _| words(caps, " "))
}

const SYMBOLS: &[(&str, &str)] = &[
    ("→", " в "),
    ("←", " из "),
    ("↔", " туда-обратно "),
    ("≤", " меньше или равно "),
    ("≥", " больше или равно "),
    ("≠", " не равно "),
    ("≈", " примерно "),
    ("±", " плюс-минус "),
    ("×", " на "),
    ("÷", " разделить на "),
    ("~", " примерно "),
    ("=", " равно "),
    ("+", " плюс "),
    ("&", " и "),
];

fn normalize_symbols(text: &str) -> String {
    let text = replace_captures(text, &MULTIPLY_SIGN, |caps, text| {
        let m = caps.get(0)?;
        if next_char(text, m.end()).map(|c| c.is_ascii_digit()).unwrap_or(false) {
            return None;
        }
        Some(format!("{} икс ", &caps[1]))
    });
    let text = ARROW_APPROX.replace_all(&text, " примерно ").to_string();
    SYMBOLS
        .iter()
        .fold(text, |text, (symbol, word)| text.replace(symbol, word))
}

fn replace_table(text: &str, table: &[(Regex, &'static str)]) -> String {
    table
        .iter()
        .fold(text.to_string(), |text, (re, with)| {
            re.replace_all(&text, *with).to_string()
        })
}

static ABBREVIATIONS: LazyLock<Vec<(Regex, &'static str)>> = LazyLock::new(|| {
    [
        (r"т\.\s*д\.", "так далее"),
        (r"т\.\s*п\.", "тому подобное"),
        (r"т\.\s*е\.", "то есть"),
        (r"т\.\s*к\.", "так как"),
        (r"т\.\s*н\.", "так называемый"),
        (r"и\s+др\.", "и другие"),
        (r"и\s+пр\.", "и прочее"),
        (r"напр\.", "например"),
        (r"см\.", "смотри"),
        (r"гг\.", "годы"),
        (r"вв\.", "века"),
        (r"ул\.", "улица"),
        (r"стр\.", "страница"),
        (r"рис\.", "рисунок"),
        (r"табл\.", "таблица"),
        (r"тыс\.", "тысяч"),
        (r"млн\.?", "миллионов"),
        (r"млрд\.?", "миллиардов"),
        (r"трлн\.?", "триллионов"),
        (r"долл\.", "долларов"),
        (r"руб\.", "рублей"),
        (r"коп\.", "копеек"),
        (r"проц\.", "процентов"),
        (r"им\.", "имени"),
        (r"ок\.", "около"),
        (r"№", "номер "),
        (r"§", "параграф "),
    ]
    .iter()
    .map(|(pattern, word)| {
        (
            Regex::new(&format!("(?i){pattern}")).unwrap(),
            *word,
        )
    })
    .collect()
});

static CLEANUP: LazyLock<Vec<(Regex, &'static str)>> = LazyLock::new(|| {
    [
        (r"[ \t]+([,.;:!?)…%])", "$1"),
        (r"([«(])\s+", "$1"),
        (r"\s*—\s*—\s*", " — "),
        (r"[ \t]{2,}", " "),
        (r"\s+", " "),
    ]
    .iter()
    .map(|(pattern, with)| (Regex::new(pattern).unwrap(), *with))
    .collect()
});

fn decimal_commas(text: &str) -> String {
    replace_captures(text, &DECIMAL_DOT, |caps, text| {
        let m = caps.get(0)?;
        let before = prev_char(text, m.start());
        if before
            .map(|c| c.is_ascii_digit() || c == '.' || is_latin(c) || is_cyr(c))
            .unwrap_or(false)
            || next_char(text, m.end())
                .map(|c| c == '.' || c.is_ascii_digit())
                .unwrap_or(false)
        {
            return None;
        }
        Some(format!("{},{}", &caps[1], &caps[2]))
    })
}

fn compact_thousands(text: &str) -> String {
    replace_captures(text, &GROUPED_THOUSANDS, |caps, _| {
        Some(format!("{}{}", &caps[1], without_spaces(&caps[2])))
    })
}

fn convert_numbers(text: &str, words: bool) -> String {
    let text = if words {
        text.replace('−', "-")
    } else {
        text.to_string()
    };
    let text = apply(
        &text,
        &[
            (&PHONE, repl_phone),
            (&DATE_DMY, |caps, text| repl_date(caps, text, false)),
            (&DATE_ISO, |caps, text| repl_date(caps, text, true)),
            (&DATE_TEXT, repl_date_text),
            (&YEAR_SPAN, |caps, _| repl_year_span(caps)),
            (&YEAR_IN_RANGE, |caps, _| repl_year_in_range(caps)),
            (&YEAR_RANGE, |caps, _| repl_year_range(caps)),
            (&YEAR, repl_year),
        ],
    );
    let text = if words {
        apply(&text, &[(&TIME, |caps, _| repl_time(caps))])
    } else {
        text
    };
    let text = apply(
        &text,
        &[
            (&SHORT_GEN, |caps, _| repl_short_gen(caps)),
            (&COMPOUND_NUM, |caps, _| repl_compound(caps)),
            (&SHORT_VULGAR, |caps, _| repl_short_vulgar(caps)),
        ],
    );
    if words {
        return apply(
            &text,
            &[
                (&FROM_TO, |caps, text| repl_from_to(caps, text, true)),
                (&ORDINAL_RANGE, repl_ordinal_range),
                (&ORDINAL_SUFFIX, repl_ordinal_suffix),
                (&MULTIPLIER, repl_multiplier),
                (&RANGE_TIMES, |caps, text| repl_range(caps, text, true)),
                (&RANGE, |caps, text| repl_range(caps, text, false)),
                (&CURRENCY_PREFIX, repl_currency),
                (&PERCENT_ADJ, repl_percent_adj),
                (&FRACTION_UNIT, |caps, text| repl_fraction(caps, text, true)),
                (&NUMBER_UNIT, |caps, text| unit_quantity(caps, text, false)),
                (&THOUSANDS_SPACE, repl_thousands),
                (&THOUSANDS_COMMA, repl_thousands),
                (&THOUSANDS_DOT, repl_thousands),
                (&FRACTION, |caps, text| repl_fraction(caps, text, false)),
                (&VERSION_WORD, repl_version_word),
                (&VERSION, repl_version),
                (&DOTTED, repl_dotted),
                (&HALF, repl_half),
                (&DECIMAL, repl_decimal),
                (&COLLECTIVE, repl_collective),
                (&INTEGER, repl_integer),
            ],
        );
    }
    let text = apply(
        &text,
        &[
            (&ORDINAL_RANGE, repl_ordinal_range),
            (&ORDINAL_SUFFIX, repl_ordinal_suffix),
            (&FROM_TO, |caps, text| repl_from_to(caps, text, false)),
            (&PERCENT_ADJ, repl_percent_adj),
            (&FRACTION_UNIT, |caps, text| repl_fraction(caps, text, true)),
            (&MULTIPLIER, repl_multiplier),
            (&RANGE, |caps, text| {
                caps.get(3)
                    .is_some()
                    .then(|| repl_range(caps, text, false))
                    .flatten()
            }),
        ],
    );
    let units: &[(&'static LazyLock<Regex>, Repl)] =
        &[(&UNIT_RE, |caps, text| unit_quantity(caps, text, true))];
    let text = apply(&text, units);
    let text = compact_thousands(&decimal_commas(&text));
    apply(&text, units)
}

pub fn normalize(text: &str, numbers: bool) -> String {
    if text.is_empty() {
        return String::new();
    }
    let mut text = text
        .replace('\u{00a0}', " ")
        .replace('\u{202f}', " ")
        .replace('\u{00ad}', "")
        .replace('\u{feff}', "");
    text = normalize_comparisons(&text);
    text = convert_numbers(&text, numbers);
    text = replace_table(&text, &ABBREVIATIONS);
    text = normalize_symbols(&text);
    replace_table(&text, &CLEANUP).trim().to_string()
}

pub fn prepare_for_qwen(text: &str) -> String {
    let has_cyrillic = text
        .chars()
        .any(|ch| ('\u{0400}'..='\u{04ff}').contains(&ch));
    crate::orthoepy::prepare(&normalize(text, has_cyrillic))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(text: &str) -> String {
        normalize(text, true)
    }

    fn native(text: &str) -> String {
        normalize(text, false)
    }

    #[test]
    fn test_cases() {
        let cases = [
            ("В 2026 году вышло 15 книг.", "В две тысячи двадцать шестом году вышло пятнадцать книг."),
            ("в 2020 году", "в две тысячи двадцатом году"),
            ("с 2020 по 2024 год", "с две тысячи двадцатого по две тысячи двадцать четвёртый год"),
            ("5-й этаж", "пятый этаж"),
            ("в 90-х годах", "в девяностых годах"),
            ("В 2020-м году", "В две тысячи двадцатом году"),
            ("21 книга", "двадцать одна книга"),
            ("1 окно", "одно окно"),
            ("2 книги", "две книги"),
            ("1000", "тысяча"),
            ("1 000 000 рублей", "миллион рублей"),
            ("3,5 кг", "три целых пять десятых килограмма"),
            ("0,5 кг", "ноль целых пять десятых килограмма"),
            ("~0.5 с", "примерно ноль пять секунд"),
            ("Скидка 15,5 %", "Скидка пятнадцать целых пять десятых процента"),
            ("50%", "пятьдесят процентов"),
            ("1/2", "одна вторая"),
            ("1,5 тыс. рублей", "полторы тысячи рублей"),
            ("Цена 3 500 руб.", "Цена три тысячи пятьсот рублей."),
            ("10–20 кг", "от десяти до двадцати килограммов"),
            ("5 км/ч", "пять километров в час"),
            ("$5", "пять долларов"),
            ("Температура -5 °C", "Температура минус пять градусов Цельсия"),
            ("25.11.2026", "двадцать пятое ноября две тысячи двадцать шестого года"),
            ("В 18:45", "В восемнадцать сорок пять"),
            ("2020–2021", "с две тысячи двадцатого по две тысячи двадцать первый"),
            ("v5.6", "версия пять точка шесть"),
            ("127.0.0.1", "сто двадцать семь точка ноль точка ноль точка один"),
            ("2+2=4", "два плюс два равно четыре"),
            ("№ 5 и § 3", "номер пять и параграф три"),
            ("т.д. и т.п.", "так далее и тому подобное"),
            ("Т.е. так", "то есть так"),
            ("OpenCode и Python", "OpenCode и Python"),
            ("от 5 до 10 кг", "от пяти до десяти килограммов"),
            ("около 5 кг", "около пяти килограммов"),
            ("к 5", "к пяти"),
            ("к 5 кг", "к пяти килограммам"),
            ("более 100", "более ста"),
            ("с 1 по 5", "с одного по пять"),
            ("10000-й", "десятитысячный"),
            ("2 000-й", "двухтысячный"),
            ("0-й", "нулевой"),
            ("5-6-й", "пятый-шестой"),
            ("в 1990-е годы", "в тысяча девятьсот девяностые годы"),
            ("к 2000-м годам", "к двухтысячным годам"),
            ("10-процентный", "десятипроцентный"),
            ("2-этажный", "двухэтажный"),
            ("2-х комнатная", "двухкомнатная"),
            ("2-х лет", "двух лет"),
            ("1/2 кг", "одна вторая килограмма"),
            ("1,5 года", "полтора года"),
            ("1,5 кг", "полтора килограмма"),
            ("5 000 000,25", "пять миллионов целых двадцать пять сотых"),
            ("774 млн параметров", "семьсот семьдесят четыре миллиона параметров"),
            ("1,7 млрд параметров", "одна целая семь десятых миллиарда параметров"),
            ("2-3 раза", "от двух до трёх раз"),
            ("2 суток", "двое суток"),
            ("2020 г", "две тысячи двадцатый год"),
            ("2020 гг.", "две тысячи двадцатые годы"),
            ("25.11.2026 г.", "двадцать пятое ноября две тысячи двадцать шестого года"),
            ("С 1 января 2025 года", "С первого января две тысячи двадцать пятого года"),
            ("1 января 2025 года", "первое января две тысячи двадцать пятого года"),
            ("с 5 января по 10 января", "с пятого января по десятое января"),
            ("к 2026 году", "к две тысячи двадцать шестому году"),
            ("№5", "номер пять"),
            ("007", "ноль ноль семь"),
            ("8 800 555 35 35", "восемь восемьсот пятьсот пятьдесят пять тридцать пять тридцать пять"),
            ("+7 (999) 123-45-67", "плюс семь девятьсот девяносто девять сто двадцать три сорок пять шестьдесят семь"),
        ];
        let mut failures = Vec::new();
        for (source, expected) in cases {
            let actual = plain(source);
            if actual != expected {
                failures.push(format!("{source:?}\n  ждали: {expected:?}\n  вышло: {actual:?}"));
            }
        }
        assert!(failures.is_empty(), "\n{}", failures.join("\n"));
    }

    #[test]
    fn native_cases() {
        let cases = [
            ("1 200", "1200"),
            ("12 345 678", "12345678"),
            ("1 200 000 руб.", "миллион двести тысяч рублей."),
            ("1 200,50 кг", "тысяча двести целых пять десятых килограмма"),
            ("10-20 кг", "от десяти до двадцати килограммов"),
            ("1 200 000 руб", "миллион двести тысяч рублей"),
            ("в 2026 году", "в две тысячи двадцать шестом году"),
            ("с 2020 по 2024 год", "с две тысячи двадцатого по две тысячи двадцать четвёртый год"),
            ("в 2020-2024 годах", "в две тысячи двадцатом — две тысячи двадцать четвёртом годах"),
            ("в 1990-х годах", "в тысяча девятьсот девяностых годах"),
            ("10 20", "10 20"),
            ("RTF < 1", "RTF меньше одного"),
            ("x > 2", "x больше двух"),
            ("a<1", "a меньше одного"),
            ("< 1 200", "меньше одной тысячи двухсот"),
            ("<div>", "<div>"),
            ("1.3×", "1,3 икс"),
            ("1.3 → 1.27", "1,3 в 1,27"),
            ("1.3 → ~1.27", "1,3 примерно 1,27"),
            ("RTF 1.01", "RTF 1,01"),
            ("~1.27", "примерно 1,27"),
            ("127.0.0.1", "127.0.0.1"),
            ("v1.2", "v1.2"),
            ("~0.5 с", "примерно ноль пять секунд"),
            ("5 с", "пять секунд"),
            ("1 с", "одна секунда"),
            ("2 с", "две секунды"),
            ("21 с", "двадцать одна секунда"),
            ("150 мс", "сто пятьдесят миллисекунд"),
            ("5 с половиной", "5 с половиной"),
            ("с 2020 года", "с две тысячи двадцатого года"),
            ("от 5 до 10 кг", "от 5 до 10 килограммов"),
            ("1/2 кг", "одна вторая килограмма"),
            ("10-процентный", "десятипроцентный"),
            ("2-х комнатная", "двухкомнатная"),
            ("в 1990-е годы", "в тысяча девятьсот девяностые годы"),
            ("25.11.2026 г.", "двадцать пятое ноября две тысячи двадцать шестого года"),
            ("С 1 января 2025 года", "С первого января две тысячи двадцать пятого года"),
            ("к 2026 году", "к две тысячи двадцать шестому году"),
            ("8 800 555 35 35", "восемь восемьсот пятьсот пятьдесят пять тридцать пять тридцать пять"),
            ("к 5", "к 5"),
            ("774 млн параметров", "семьсот семьдесят четыре миллиона параметров"),
            ("1,7 млрд параметров", "одна целая семь десятых миллиарда параметров"),
            ("774 тыс. параметров", "семьсот семьдесят четыре тысячи параметров"),
        ];
        let mut failures = Vec::new();
        for (source, expected) in cases {
            let actual = native(source);
            if actual != expected {
                failures.push(format!("native {source:?}\n  ждали: {expected:?}\n  вышло: {actual:?}"));
            }
        }
        assert!(failures.is_empty(), "\n{}", failures.join("\n"));
    }

    #[test]
    fn prepare_applies_orthoepy_and_keeps_latin() {
        assert_eq!(
            prepare_for_qwen("Свекла и модель в 2020 году"),
            "Свёкла и модэль в две тысячи двадцатом году"
        );
        assert_eq!(
            prepare_for_qwen("Свекла в 2020 году, 5 кг — OpenCode"),
            "Свёкла в две тысячи двадцатом году, пять килограммов — OpenCode"
        );
        assert_eq!(prepare_for_qwen("OpenCode 2026"), "OpenCode 2026");
    }
}

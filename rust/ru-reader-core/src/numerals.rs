#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gender {
    M,
    F,
    N,
    P,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Case {
    Nom,
    Gen,
    Dat,
    Acc,
    Ins,
    Prep,
}

const ONES_NOM_M: [&str; 10] = [
    "ноль", "один", "два", "три", "четыре", "пять", "шесть", "семь", "восемь", "девять",
];
const ONES_NOM_F: [&str; 10] = [
    "ноль", "одна", "две", "три", "четыре", "пять", "шесть", "семь", "восемь", "девять",
];
const ONES_NOM_N: [&str; 10] = [
    "ноль", "одно", "два", "три", "четыре", "пять", "шесть", "семь", "восемь", "девять",
];
const ONES_NOM_P: [&str; 10] = [
    "ноль", "одни", "двое", "трое", "четверо", "пять", "шесть", "семь", "восемь", "девять",
];
const ONES_GEN: [&str; 10] = [
    "ноля", "одного", "двух", "трёх", "четырёх", "пяти", "шести", "семи", "восьми", "девяти",
];
const ONES_DAT: [&str; 10] = [
    "нолю", "одному", "двум", "трём", "четырём", "пяти", "шести", "семи", "восьми", "девяти",
];
const ONES_INS: [&str; 10] = [
    "нолём", "одним", "двумя", "тремя", "четырьмя", "пятью", "шестью", "семью", "восемью",
    "девятью",
];
const ONES_PREP: [&str; 10] = [
    "ноле", "одном", "двух", "трёх", "четырёх", "пяти", "шести", "семи", "восьми", "девяти",
];

const TEENS_NOM: [&str; 10] = [
    "десять",
    "одиннадцать",
    "двенадцать",
    "тринадцать",
    "четырнадцать",
    "пятнадцать",
    "шестнадцать",
    "семнадцать",
    "восемнадцать",
    "девятнадцать",
];
const TEENS_OBL: [&str; 10] = [
    "десяти",
    "одиннадцати",
    "двенадцати",
    "тринадцати",
    "четырнадцати",
    "пятнадцати",
    "шестнадцати",
    "семнадцати",
    "восемнадцати",
    "девятнадцати",
];
const TEENS_INS: [&str; 10] = [
    "десятью",
    "одиннадцатью",
    "двенадцатью",
    "тринадцатью",
    "четырнадцатью",
    "пятнадцатью",
    "шестнадцатью",
    "семнадцатью",
    "восемнадцатью",
    "девятнадцатью",
];

const TENS_NOM: [&str; 10] = [
    "", "", "двадцать", "тридцать", "сорок", "пятьдесят", "шестьдесят", "семьдесят",
    "восемьдесят", "девяносто",
];
const TENS_OBL: [&str; 10] = [
    "", "", "двадцати", "тридцати", "сорока", "пятидесяти", "шестидесяти", "семидесяти",
    "восьмидесяти", "девяноста",
];
const TENS_INS: [&str; 10] = [
    "", "", "двадцатью", "тридцатью", "сорока", "пятьюдесятью", "шестьюдесятью",
    "семьюдесятью", "восемьюдесятью", "девяноста",
];

const HUNDREDS_NOM: [&str; 10] = [
    "", "сто", "двести", "триста", "четыреста", "пятьсот", "шестьсот", "семьсот",
    "восемьсот", "девятьсот",
];
const HUNDREDS_GEN: [&str; 10] = [
    "", "ста", "двухсот", "трёхсот", "четырёхсот", "пятисот", "шестисот", "семисот",
    "восьмисот", "девятисот",
];
const HUNDREDS_DAT: [&str; 10] = [
    "", "ста", "двумстам", "трёмстам", "четырёмстам", "пятистам", "шестистам", "семистам",
    "восьмистам", "девятистам",
];
const HUNDREDS_INS: [&str; 10] = [
    "", "ста", "двумястами", "тремястами", "четырьмястами", "пятьюстами", "шестьюстами",
    "семьюстами", "восемьюстами", "девятьюстами",
];
const HUNDREDS_PREP: [&str; 10] = [
    "", "ста", "двухстах", "трёхстах", "четырёхстах", "пятистах", "шестистах", "семистах",
    "восьмистах", "девятистах",
];

type ScaleForms = [[&'static str; 3]; 6];

const THOUSAND: ScaleForms = [
    ["тысяча", "тысячи", "тысяч"],
    ["тысячи", "тысяч", "тысяч"],
    ["тысяче", "тысячам", "тысячам"],
    ["тысячу", "тысячи", "тысяч"],
    ["тысячей", "тысячами", "тысячами"],
    ["тысяче", "тысячах", "тысячах"],
];
const MILLION: ScaleForms = [
    ["миллион", "миллиона", "миллионов"],
    ["миллиона", "миллионов", "миллионов"],
    ["миллиону", "миллионам", "миллионам"],
    ["миллион", "миллиона", "миллионов"],
    ["миллионом", "миллионами", "миллионами"],
    ["миллионе", "миллионах", "миллионах"],
];
const BILLION: ScaleForms = [
    ["миллиард", "миллиарда", "миллиардов"],
    ["миллиарда", "миллиардов", "миллиардов"],
    ["миллиарду", "миллиардам", "миллиардам"],
    ["миллиард", "миллиарда", "миллиардов"],
    ["миллиардом", "миллиардами", "миллиардами"],
    ["миллиарде", "миллиардах", "миллиардах"],
];
const TRILLION: ScaleForms = [
    ["триллион", "триллиона", "триллионов"],
    ["триллиона", "триллионов", "триллионов"],
    ["триллиону", "триллионам", "триллионам"],
    ["триллион", "триллиона", "триллионов"],
    ["триллионом", "триллионами", "триллионами"],
    ["триллионе", "триллионах", "триллионах"],
];
const QUADRILLION: ScaleForms = [
    ["квадриллион", "квадриллиона", "квадриллионов"],
    ["квадриллиона", "квадриллионов", "квадриллионов"],
    ["квадриллиону", "квадриллионам", "квадриллионам"],
    ["квадриллион", "квадриллиона", "квадриллионов"],
    ["квадриллионом", "квадриллионами", "квадриллионами"],
    ["квадриллионе", "квадриллионах", "квадриллионах"],
];

fn case_index(case: Case) -> usize {
    case as usize
}

fn gender_index(gender: Gender) -> usize {
    gender as usize
}

fn one_word(n: u64, case: Case, gender: Gender) -> &'static str {
    let index = (n % 10) as usize;
    let one = gender == Gender::F && index == 1;
    let ones = match gender {
        Gender::M => ONES_NOM_M,
        Gender::F => ONES_NOM_F,
        Gender::N => ONES_NOM_N,
        Gender::P => ONES_NOM_P,
    };
    match case {
        Case::Nom => ones[index],
        Case::Gen if one => "одной",
        Case::Dat if one => "одной",
        Case::Ins if one => "одной",
        Case::Prep if one => "одной",
        Case::Gen => ONES_GEN[index],
        Case::Dat => ONES_DAT[index],
        Case::Ins => ONES_INS[index],
        Case::Prep => ONES_PREP[index],
        Case::Acc => match (gender, index) {
            (Gender::F, 1) => "одну",
            (Gender::F, 2) => "две",
            (Gender::N, 1) => "одно",
            (_, 1) => "один",
            (_, n) if n < 5 => ONES_NOM_M[n],
            _ => ONES_NOM_M[index],
        },
    }
}

fn teen_word(n: u64, case: Case) -> &'static str {
    let index = (n % 10) as usize;
    match case {
        Case::Nom | Case::Acc => TEENS_NOM[index],
        Case::Ins => TEENS_INS[index],
        _ => TEENS_OBL[index],
    }
}

fn tens_word(tens: u64, case: Case) -> &'static str {
    let index = tens as usize;
    match case {
        Case::Nom | Case::Acc => TENS_NOM[index],
        Case::Ins => TENS_INS[index],
        _ => TENS_OBL[index],
    }
}

fn hundreds_word(hundreds: u64, case: Case) -> &'static str {
    let index = hundreds as usize;
    match case {
        Case::Nom | Case::Acc => HUNDREDS_NOM[index],
        Case::Gen => HUNDREDS_GEN[index],
        Case::Dat => HUNDREDS_DAT[index],
        Case::Ins => HUNDREDS_INS[index],
        Case::Prep => HUNDREDS_PREP[index],
    }
}

fn under_1000(n: u64, case: Case, gender: Gender) -> String {
    let mut parts: Vec<&str> = Vec::new();
    let hundreds = n / 100;
    let rest = n % 100;
    if hundreds > 0 {
        parts.push(hundreds_word(hundreds, case));
    }
    if rest >= 20 {
        parts.push(tens_word(rest / 10, case));
        if rest % 10 > 0 {
            parts.push(one_word(rest, case, gender));
        }
    } else if rest >= 10 {
        parts.push(teen_word(rest, case));
    } else if rest > 0 {
        parts.push(one_word(rest, case, gender));
    }
    parts.join(" ")
}

fn form_index(count: u64, case: Case) -> usize {
    if count % 10 == 1 && count % 100 != 11 {
        0
    } else if matches!(case, Case::Nom | Case::Acc) && (2..=4).contains(&(count % 10)) {
        1
    } else {
        2
    }
}

fn scale_forms(scale: u64) -> &'static ScaleForms {
    match scale {
        1_000 => &THOUSAND,
        1_000_000 => &MILLION,
        1_000_000_000 => &BILLION,
        1_000_000_000_000 => &TRILLION,
        _ => &QUADRILLION,
    }
}

fn scale_word(scale: u64, count: u64, case: Case) -> &'static str {
    let forms = scale_forms(scale);
    forms[case_index(case)][form_index(count, case)]
}

fn cardinal(n: u64, case: Case, gender: Gender) -> String {
    if n == 0 {
        return one_word(0, case, gender).to_string();
    }
    const SCALES: [(u64, Gender); 5] = [
        (1_000_000_000_000_000, Gender::M),
        (1_000_000_000_000, Gender::M),
        (1_000_000_000, Gender::M),
        (1_000_000, Gender::M),
        (1_000, Gender::F),
    ];
    let mut parts: Vec<String> = Vec::new();
    let mut left = n;
    let count_case = if matches!(case, Case::Nom | Case::Acc) {
        Case::Nom
    } else {
        case
    };
    for (scale, scale_gender) in SCALES {
        if left >= scale {
            let count = left / scale;
            left %= scale;
            parts.push(cardinal(count, count_case, scale_gender));
            parts.push(scale_word(scale, count, case).to_string());
        }
    }
    if left > 0 {
        parts.push(under_1000(left, case, gender));
    }
    parts.join(" ")
}

fn drop_one_prefix(text: &str) -> String {
    for prefix in ["одна ", "один "] {
        if let Some(rest) = text.strip_prefix(prefix) {
            if ["тысяч", "миллион", "миллиард", "триллион", "квадриллион"]
                .iter()
                .any(|stem| rest.starts_with(stem))
            {
                return rest.to_string();
            }
        }
    }
    text.to_string()
}

pub fn plural<'a>(n: i64, forms: (&'a str, &'a str, &'a str)) -> &'a str {
    let n = n.unsigned_abs() % 100;
    if (11..=14).contains(&n) {
        return forms.2;
    }
    match n % 10 {
        1 => forms.0,
        2..=4 => forms.1,
        _ => forms.2,
    }
}

fn with_sign<F: Fn(u64) -> String>(n: i64, f: F) -> String {
    if n < 0 {
        format!("минус {}", f(n.unsigned_abs()))
    } else {
        f(n as u64)
    }
}

pub fn number_to_words(n: i64, gender: Gender) -> String {
    with_sign(n, |n| drop_one_prefix(&cardinal(n, Case::Nom, gender)))
}

pub fn genitive_to_words(n: i64, gender: Gender) -> String {
    with_sign(n, |n| cardinal(n, Case::Gen, gender))
}

pub fn dative_to_words(n: i64, gender: Gender) -> String {
    with_sign(n, |n| cardinal(n, Case::Dat, gender))
}

pub fn number_in_case(n: i64, case: Case, gender: Gender) -> String {
    with_sign(n, |n| cardinal(n, case, gender))
}

pub fn combining_prefix(n: u64) -> String {
    if n == 1_000 {
        return "тысяче".to_string();
    }
    if n > 1_000 && n < 1_000_000 && n % 1_000 == 0 {
        return format!("{}тысяче", combining_prefix(n / 1_000));
    }
    let words = genitive_to_words(n as i64, Gender::M).replace(' ', "");
    if words == "ста" {
        return "сто".to_string();
    }
    let mut words = if let Some(rest) = words.strip_prefix("ста") {
        format!("сто{rest}")
    } else {
        words
    };
    if let Some(stem) = words.strip_suffix("одного") {
        words = format!("{stem}одно");
    } else if let Some(stem) = words.strip_suffix("одной") {
        words = format!("{stem}одно");
    }
    words
}


#[derive(Clone, Copy, PartialEq, Eq)]
enum OrdKind {
    Hard,
    Stress,
    Soft,
}

fn ordinal_entry(n: u64) -> &'static (&'static str, OrdKind) {
    const ENTRIES: [(&str, OrdKind); 20] = [
        ("нулев", OrdKind::Stress),
        ("перв", OrdKind::Hard),
        ("втор", OrdKind::Stress),
        ("трет", OrdKind::Soft),
        ("четвёрт", OrdKind::Hard),
        ("пят", OrdKind::Hard),
        ("шест", OrdKind::Stress),
        ("седьм", OrdKind::Stress),
        ("восьм", OrdKind::Stress),
        ("девят", OrdKind::Hard),
        ("десят", OrdKind::Hard),
        ("одиннадцат", OrdKind::Hard),
        ("двенадцат", OrdKind::Hard),
        ("тринадцат", OrdKind::Hard),
        ("четырнадцат", OrdKind::Hard),
        ("пятнадцат", OrdKind::Hard),
        ("шестнадцат", OrdKind::Hard),
        ("семнадцат", OrdKind::Hard),
        ("восемнадцат", OrdKind::Hard),
        ("девятнадцат", OrdKind::Hard),
    ];
    &ENTRIES[n as usize]
}

fn tens_ordinal_entry(tens: u64) -> &'static (&'static str, OrdKind) {
    const ENTRIES: [(&str, OrdKind); 10] = [
        ("", OrdKind::Hard),
        ("", OrdKind::Hard),
        ("двадцат", OrdKind::Hard),
        ("тридцат", OrdKind::Hard),
        ("сороков", OrdKind::Stress),
        ("пятидесят", OrdKind::Hard),
        ("шестидесят", OrdKind::Hard),
        ("семидесят", OrdKind::Hard),
        ("восьмидесят", OrdKind::Hard),
        ("девяност", OrdKind::Hard),
    ];
    &ENTRIES[tens as usize]
}

fn hundreds_ordinal_entry(hundreds: u64) -> &'static (&'static str, OrdKind) {
    const ENTRIES: [(&str, OrdKind); 10] = [
        ("", OrdKind::Hard),
        ("сот", OrdKind::Hard),
        ("двухсот", OrdKind::Hard),
        ("трёхсот", OrdKind::Hard),
        ("четырёхсот", OrdKind::Hard),
        ("пятисот", OrdKind::Hard),
        ("шестисот", OrdKind::Hard),
        ("семисот", OrdKind::Hard),
        ("восьмисот", OrdKind::Hard),
        ("девятисот", OrdKind::Hard),
    ];
    &ENTRIES[hundreds as usize]
}

const HARD_ENDINGS: [[&str; 4]; 6] = [
    ["ый", "ая", "ое", "ые"],
    ["ого", "ой", "ого", "ых"],
    ["ому", "ой", "ому", "ым"],
    ["ый", "ую", "ое", "ые"],
    ["ым", "ой", "ым", "ыми"],
    ["ом", "ой", "ом", "ых"],
];

const SOFT_ENDINGS: [[&str; 4]; 6] = [
    ["ий", "ья", "ье", "ьи"],
    ["ьего", "ьей", "ьего", "ьих"],
    ["ьему", "ьей", "ьему", "ьим"],
    ["ий", "ью", "ье", "ьи"],
    ["ьим", "ьей", "ьим", "ьими"],
    ["ьем", "ьей", "ьем", "ьих"],
];

fn inflect(stem: &str, kind: OrdKind, case: Case, gender: Gender) -> String {
    let table = if kind == OrdKind::Soft {
        &SOFT_ENDINGS
    } else {
        &HARD_ENDINGS
    };
    let suffix = match (kind, case, gender) {
        (OrdKind::Stress, Case::Nom | Case::Acc, Gender::M) => "ой",
        _ => table[case_index(case)][gender_index(gender)],
    };
    format!("{stem}{suffix}")
}

fn ordinal_word(n: u64, case: Case, gender: Gender) -> String {
    let (stem, kind) = *ordinal_entry(n);
    inflect(stem, kind, case, gender)
}

fn under_1000_ordinal(n: u64, case: Case, gender: Gender) -> String {
    if n < 20 {
        return ordinal_word(n, case, gender);
    }
    if n < 100 {
        let tens = n / 10;
        let rest = n % 10;
        if rest == 0 {
            let (stem, kind) = *tens_ordinal_entry(tens);
            return inflect(stem, kind, case, gender);
        }
        return format!(
            "{} {}",
            TENS_NOM[tens as usize],
            ordinal_word(rest, case, gender)
        );
    }
    let hundreds = n / 100;
    let rest = n % 100;
    if rest == 0 {
        let (stem, kind) = *hundreds_ordinal_entry(hundreds);
        return inflect(stem, kind, case, gender);
    }
    format!(
        "{} {}",
        HUNDREDS_NOM[hundreds as usize],
        under_1000_ordinal(rest, case, gender)
    )
}

fn ordinal_positive(n: u64, case: Case, gender: Gender) -> String {
    if n == 0 {
        return ordinal_word(0, case, gender);
    }
    const SCALES: [(u64, &str); 5] = [
        (1_000_000_000_000_000, "квадриллионн"),
        (1_000_000_000_000, "триллионн"),
        (1_000_000_000, "миллиардн"),
        (1_000_000, "миллионн"),
        (1_000, "тысячн"),
    ];
    if n >= 1_000 {
        for (scale, stem) in SCALES {
            if n % scale == 0 {
                let count = n / scale;
                if count == 1 {
                    return inflect(stem, OrdKind::Hard, case, gender);
                }
                if count < 1_000 {
                    return format!(
                        "{}",
                        combining_prefix(count) + &inflect(stem, OrdKind::Hard, case, gender)
                    );
                }
            }
        }
    }
    let mut low = n % 1_000;
    if low == 0 {
        low = 1_000;
    }
    let high = n - low;
    let low_words = if low == 1_000 {
        inflect("тысячн", OrdKind::Hard, case, gender)
    } else {
        under_1000_ordinal(low, case, gender)
    };
    if high == 0 {
        low_words
    } else {
        format!("{} {}", number_to_words(high as i64, Gender::M), low_words)
    }
}

pub fn ordinal_to_words(n: i64, case: Case, gender: Gender) -> String {
    if n < 0 {
        format!("минус {}", ordinal_positive(n.unsigned_abs(), case, gender))
    } else {
        ordinal_positive(n as u64, case, gender)
    }
}


pub fn digits_to_words(digits: &str) -> String {
    digits
        .chars()
        .filter(|c| c.is_ascii_digit())
        .map(|c| number_to_words(c.to_digit(10).unwrap() as i64, Gender::M))
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn fraction_denominator(denominator: u64, numerator: u64, case: Case) -> String {
    let singular = numerator % 10 == 1 && numerator % 100 != 11;
    let gender = if singular { Gender::F } else { Gender::P };
    let case = if case == Case::Gen || singular {
        case
    } else {
        Case::Gen
    };
    ordinal_to_words(denominator as i64, case, gender)
}

pub fn decimal_to_words(text: &str, case: Case) -> String {
    let mut cleaned: String = text
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '\u{00a0}' && *c != '\u{202f}')
        .collect();
    cleaned = cleaned.replace(',', ".");
    let mut sign = String::new();
    if let Some(rest) = cleaned.strip_prefix('-') {
        sign.push_str("минус ");
        cleaned = rest.to_string();
    }
    let (whole_text, frac_text) = match cleaned.split_once('.') {
        Some((whole, frac)) => (whole, frac),
        None => (cleaned.as_str(), ""),
    };
    let whole: i64 = if whole_text.is_empty() {
        0
    } else {
        whole_text.parse().unwrap_or(0)
    };
    let frac = frac_text.trim_end_matches('0');
    if frac.is_empty() {
        return format!(
            "{}{}",
            sign,
            number_in_case(whole, case, Gender::F)
        );
    }
    if frac.chars().count() > 3 {
        return format!(
            "{}{} запятая {}",
            sign,
            number_in_case(whole, case, Gender::F),
            digits_to_words(frac)
        );
    }
    let numerator: u64 = frac.parse().unwrap_or(0);
    let denominator = 10u64.pow(frac.chars().count() as u32);
    if case == Case::Gen {
        let whole_noun = if whole % 10 == 1 && whole % 100 != 11 {
            "целой"
        } else {
            "целых"
        };
        return format!(
            "{}{} {} {} {}",
            sign,
            genitive_to_words(whole, Gender::F),
            whole_noun,
            genitive_to_words(numerator as i64, Gender::F),
            fraction_denominator(denominator, numerator, Case::Gen)
        );
    }
    format!(
        "{}{} {} {} {}",
        sign,
        number_to_words(whole, Gender::F),
        plural(whole, ("целая", "целых", "целых")),
        number_to_words(numerator as i64, Gender::F),
        fraction_denominator(denominator, numerator, case)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cardinal_gender_and_case() {
        assert_eq!(number_to_words(2, Gender::F), "две");
        assert_eq!(number_to_words(1, Gender::N), "одно");
        assert_eq!(number_to_words(1000, Gender::M), "тысяча");
        assert_eq!(number_to_words(1_000_000, Gender::M), "миллион");
        assert_eq!(genitive_to_words(5, Gender::M), "пяти");
        assert_eq!(genitive_to_words(100, Gender::M), "ста");
        assert_eq!(genitive_to_words(1200, Gender::M), "одной тысячи двухсот");
        assert_eq!(dative_to_words(200, Gender::M), "двумстам");
        assert_eq!(number_in_case(21, Case::Gen, Gender::F), "двадцати одной");
    }

    #[test]
    fn ordinals_match_reference() {
        assert_eq!(ordinal_to_words(0, Case::Nom, Gender::M), "нулевой");
        assert_eq!(ordinal_to_words(2026, Case::Prep, Gender::M), "две тысячи двадцать шестом");
        assert_eq!(ordinal_to_words(3, Case::Gen, Gender::F), "третьей");
        assert_eq!(ordinal_to_words(10_000, Case::Nom, Gender::M), "десятитысячный");
        assert_eq!(ordinal_to_words(2_000, Case::Nom, Gender::M), "двухтысячный");
        assert_eq!(ordinal_to_words(1990, Case::Nom, Gender::P), "тысяча девятьсот девяностые");
        assert_eq!(ordinal_to_words(2000, Case::Dat, Gender::P), "двухтысячным");
    }

    #[test]
    fn decimals() {
        assert_eq!(
            decimal_to_words("3,5", Case::Nom),
            "три целых пять десятых"
        );
        assert_eq!(
            decimal_to_words("5 000 000,25", Case::Nom),
            "пять миллионов целых двадцать пять сотых"
        );
        assert_eq!(
            decimal_to_words("1,7", Case::Nom),
            "одна целая семь десятых"
        );
    }
}

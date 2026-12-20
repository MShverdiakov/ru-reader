use crate::{accent, normalize, orthoepy, pronounce, text};

pub fn prepare(source: &str) -> String {
    let cleaned = text::clean(source);
    let (with_terms, _) = pronounce::apply(&cleaned);
    let normalized = normalize::prepare_for_qwen(&with_terms);
    let (again, _) = pronounce::apply(&normalized);
    let finished = text::finish_sentence(&again);
    let accented = accent::apply(&finished);
    let stressed = pronounce::apply_stress(&accented);
    let finalized = orthoepy::finalize(&stressed);
    text::join_hyphens(&finalized)
}

#[cfg(test)]
mod tests {
    use super::prepare;

    fn plain(text: &str) -> String {
        text.replace('\u{0301}', "")
    }

    #[test]
    fn numbers_dates_and_terms_are_native() {
        let text = plain(&prepare("Python 3.12, 1 200 000 рублей, 3,5 %."));
        assert!(text.contains("три точка двенадцать"), "{text}");
        assert!(text.contains("миллион двести тысяч"), "{text}");
        assert!(text.contains("три целых пять десятых процента"), "{text}");
        assert!(!text.contains('1'), "{text}");
    }

    #[test]
    fn dates_follow_prepositions() {
        let text = plain(&prepare("С 12.05.2026 по 01.06.2026.")).to_lowercase();
        assert!(text.contains("с двенадцатого мая"), "{text}");
        assert!(text.contains("по первое июня"), "{text}");
    }

    #[test]
    fn dictionary_and_qwen_name() {
        let text = plain(&prepare("Qwen3-TTS, JSON, OpenCode, Rust."));
        assert!(text.contains("Qwen TTS"), "{text}");
        assert!(text.contains("джейсон"), "{text}");
        assert!(text.contains("оупен"), "{text}");
    }

    #[test]
    fn ё_and_hard_e() {
        let text = plain(&prepare("Свекла, полет, проект, компьютер, афера.")).to_lowercase();
        assert!(text.contains("свёкла"), "{text}");
        assert!(text.contains("полёт"), "{text}");
        assert!(text.contains("проект"), "{text}");
        assert!(text.contains("компьютер"), "{text}");
        assert!(text.contains("афера"), "{text}");
    }
}

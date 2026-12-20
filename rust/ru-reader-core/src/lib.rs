#[macro_export]
macro_rules! re {
    ($($name:ident = $pattern:expr;)*) => {
        $(static $name: std::sync::LazyLock<regex::Regex> =
            std::sync::LazyLock::new(|| regex::Regex::new($pattern).unwrap());)*
    };
}

pub mod accent;
pub mod audio;
pub mod config;
pub mod engine;
pub mod numerals;
pub mod normalize;
pub mod orthoepy;
pub mod pauses;
pub mod platform;
pub mod prepare;
pub mod pronounce;
pub mod qwen;
pub mod runs;
pub mod server;
pub mod text;

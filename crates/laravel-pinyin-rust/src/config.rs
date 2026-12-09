use laravel::config::Section;
use pinyin_rust::ToneStyle;

/// Package config (`config/laravel_pinyin_rust.rs` when published).
#[derive(Debug, Clone, Section)]
pub struct OvertruePinyinConfig {
    /// Default tone style for injected converter (`symbol`, `none`, `number`).
    #[env("PINYIN_TONE_STYLE", default = "symbol")]
    pub default_tone_style: String,
}

impl OvertruePinyinConfig {
    #[must_use]
    pub fn tone_style(&self) -> ToneStyle {
        ToneStyle::parse(&self.default_tone_style).unwrap_or(ToneStyle::Symbol)
    }
}

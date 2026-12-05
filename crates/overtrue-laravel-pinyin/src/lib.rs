//! Laravel Rust integration for [overtrue-pinyin](../overtrue-pinyin).

mod config;
mod provider;

pub use config::OvertruePinyinConfig;
pub use overtrue_pinyin::{
    Converter, HeteronymCollection, Pinyin, PinyinList, ToneStyle, YuSpelling,
};
pub use provider::OvertruePinyinServiceProvider;

/// Type alias for injection: `Inject<PinyinGateway>` or `Inject<Converter>`.
pub type PinyinGateway = Converter;

/// Convenience wrapper using the shared container [`Converter`] default tone.
///
/// Prefer `Inject<Converter>` and calling `Pinyin::*` with an explicit [`ToneStyle`] per request
/// when you need overrides.
#[must_use]
pub fn with_converter(converter: &Converter) -> Converter {
    converter.clone()
}

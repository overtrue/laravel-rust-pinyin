//! Laravel Rust integration for [overtrue-pinyin](../overtrue-pinyin).

mod config;
mod provider;

pub use config::OvertruePinyinConfig;
pub use overtrue_pinyin::{
    Converter, HeteronymCollection, Pinyin, PinyinList, ToneStyle, YuSpelling,
};
pub use provider::OvertruePinyinServiceProvider;

/// Injected shared [`Converter`] from the container (configured via `PINYIN_TONE_STYLE`).
pub type PinyinGateway = Converter;

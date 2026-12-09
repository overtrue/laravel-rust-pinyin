//! Laravel Rust integration for [pinyin-rust](../pinyin-rust).

mod config;
mod provider;

pub use config::OvertruePinyinConfig;
pub use pinyin_rust::{Converter, HeteronymCollection, Pinyin, PinyinList, ToneStyle, YuSpelling};
pub use provider::OvertruePinyinServiceProvider;

/// Injected shared [`Converter`] from the container (configured via `PINYIN_TONE_STYLE`).
pub type PinyinGateway = Converter;

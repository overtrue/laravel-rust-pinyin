//! Chinese → pinyin conversion aligned with [overtrue/pinyin](https://github.com/overtrue/pinyin) 6.x.
//!
//! Dictionary data is vendored from the same lineage as overtrue/pinyin
//! ([mozillazg/pinyin-data](https://github.com/mozillazg/pinyin-data)); see `data/README.md`.

mod collection;
mod converter;
mod dict;
mod error;
mod pinyin;
mod tone;

pub use collection::{HeteronymCollection, HeteronymValue, PinyinList};
pub use converter::Converter;
pub use error::{Error, Result};
pub use pinyin::Pinyin;
pub use tone::{ToneStyle, YuSpelling};

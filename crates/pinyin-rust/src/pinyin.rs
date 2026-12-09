use once_cell::sync::Lazy;
use regex::Regex;

use crate::collection::{HeteronymCollection, PinyinList};
use crate::converter::Converter;
use crate::error::Result;
use crate::tone::ToneStyle;

static ABBR_MULTI_DIGIT: Lazy<Regex> = Lazy::new(|| Regex::new(r"\d{2,}").unwrap());

/// Entry point mirroring overtrue/pinyin `Pinyin` static helpers.
#[derive(Debug, Clone, Default)]
pub struct Pinyin;

impl Pinyin {
    #[must_use]
    pub fn converter() -> Converter {
        Converter::default()
    }

    #[must_use]
    pub fn sentence(string: &str, tone_style: ToneStyle) -> PinyinList {
        Self::converter()
            .with_tone_style(tone_style)
            .convert(string)
    }

    #[must_use]
    pub fn full_sentence(string: &str, tone_style: ToneStyle) -> PinyinList {
        Self::converter()
            .no_cleanup()
            .with_tone_style(tone_style)
            .convert(string)
    }

    #[must_use]
    pub fn phrase(string: &str, tone_style: ToneStyle) -> PinyinList {
        Self::converter()
            .no_punctuation()
            .with_tone_style(tone_style)
            .convert(string)
    }

    #[must_use]
    pub fn name(name: &str, tone_style: ToneStyle) -> PinyinList {
        Self::converter()
            .surname()
            .with_tone_style(tone_style)
            .convert(name)
    }

    /// Passport name; default tone is [`ToneStyle::None`] (overtrue/pinyin `passportName`).
    #[must_use]
    pub fn passport_name(name: &str) -> PinyinList {
        Self::passport_name_with_tone(name, ToneStyle::None)
    }

    #[must_use]
    pub fn passport_name_with_tone(name: &str, tone_style: ToneStyle) -> PinyinList {
        Self::converter()
            .surname()
            .yu_to_yu()
            .with_tone_style(tone_style)
            .convert(name)
    }

    #[must_use]
    pub fn heteronym(string: &str, tone_style: ToneStyle, as_list: bool) -> HeteronymCollection {
        Self::converter()
            .heteronym(as_list)
            .with_tone_style(tone_style)
            .convert_heteronym(string)
    }

    #[must_use]
    pub fn heteronym_as_list(string: &str, tone_style: ToneStyle) -> HeteronymCollection {
        Self::heteronym(string, tone_style, true)
    }

    #[must_use]
    pub fn chars(string: &str, tone_style: ToneStyle) -> HeteronymCollection {
        Self::converter()
            .only_hans()
            .no_words()
            .with_tone_style(tone_style)
            .convert_chars(string)
    }

    pub fn permalink(string: &str, delimiter: &str) -> Result<String> {
        crate::error::validate_permalink_delimiter(delimiter)?;
        Ok(Self::converter()
            .no_punctuation()
            .no_tone()
            .convert(string)
            .join(delimiter))
    }

    #[must_use]
    pub fn abbr(string: &str) -> PinyinList {
        Self::abbr_opts(string, false, false)
    }

    #[must_use]
    pub fn name_abbr(string: &str) -> PinyinList {
        Self::abbr_opts(string, true, false)
    }

    #[must_use]
    pub fn abbr_opts(string: &str, as_name: bool, preserve_english_words: bool) -> PinyinList {
        let mut converter = Self::converter().no_tone().no_punctuation();
        if as_name {
            converter = converter.surname();
        }
        let list = converter.convert(string);
        PinyinList(
            list.0
                .into_iter()
                .map(|pinyin| abbr_token(string, &pinyin, preserve_english_words))
                .collect(),
        )
    }
}

fn abbr_token(source: &str, pinyin: &str, preserve_english: bool) -> String {
    if preserve_english && source.contains(pinyin) {
        return pinyin.to_owned();
    }
    if pinyin.chars().all(|c| c.is_ascii_digit()) {
        return pinyin.to_owned();
    }
    if ABBR_MULTI_DIGIT.is_match(pinyin) {
        return pinyin.to_owned();
    }
    pinyin
        .chars()
        .next()
        .map(|c| c.to_string())
        .unwrap_or_default()
}

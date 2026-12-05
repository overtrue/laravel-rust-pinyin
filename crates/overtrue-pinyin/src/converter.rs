use std::collections::HashMap;

use once_cell::sync::Lazy;
use regex::Regex;

use crate::collection::{HeteronymCollection, HeteronymValue, PinyinList};
use crate::dict::DICTIONARY;
use crate::tone::{ToneStyle, YuSpelling, format_tone};

static ALPHA_NUM: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)[a-z0-9_-]+").unwrap());
static PUNCTUATION: Lazy<Regex> = Lazy::new(|| Regex::new(r"^\p{P}$").unwrap());
static SEPARATOR: Lazy<Regex> = Lazy::new(|| Regex::new(r"^\p{Z}$").unwrap());
static MARK: Lazy<Regex> = Lazy::new(|| Regex::new(r"^\p{M}$").unwrap());

/// Fluent converter options (mirrors overtrue/pinyin converter flags).
#[derive(Debug, Clone)]
pub struct Converter {
    pub tone_style: ToneStyle,
    pub yu_spelling: YuSpelling,
    pub heteronym_as_list: bool,
    pub as_surname: bool,
    pub no_words: bool,
    pub cleanup: bool,
    pub keep_alpha: bool,
    pub keep_number: bool,
    pub keep_punctuation: bool,
}

impl Default for Converter {
    fn default() -> Self {
        Self {
            tone_style: ToneStyle::Symbol,
            yu_spelling: YuSpelling::V,
            heteronym_as_list: false,
            as_surname: false,
            no_words: false,
            cleanup: true,
            keep_alpha: true,
            keep_number: true,
            keep_punctuation: true,
        }
    }
}

impl Converter {
    #[must_use]
    pub fn with_tone_style(mut self, style: ToneStyle) -> Self {
        self.tone_style = style;
        self
    }

    #[must_use]
    pub fn no_tone(mut self) -> Self {
        self.tone_style = ToneStyle::None;
        self
    }

    #[must_use]
    pub fn surname(mut self) -> Self {
        self.as_surname = true;
        self
    }

    #[must_use]
    pub fn no_cleanup(mut self) -> Self {
        self.cleanup = false;
        self
    }

    #[must_use]
    pub fn no_punctuation(mut self) -> Self {
        self.keep_punctuation = false;
        self
    }

    #[must_use]
    pub fn no_words(mut self) -> Self {
        self.no_words = true;
        self
    }

    #[must_use]
    pub fn only_hans(mut self) -> Self {
        self.keep_alpha = false;
        self.keep_number = false;
        self.keep_punctuation = false;
        self
    }

    #[must_use]
    pub fn heteronym(mut self, as_list: bool) -> Self {
        self.heteronym_as_list = as_list;
        self
    }

    #[must_use]
    pub fn yu_to_v(mut self) -> Self {
        self.yu_spelling = YuSpelling::V;
        self
    }

    #[must_use]
    pub fn yu_to_u(mut self) -> Self {
        self.yu_spelling = YuSpelling::U;
        self
    }

    #[must_use]
    pub fn yu_to_yu(mut self) -> Self {
        self.yu_spelling = YuSpelling::Yu;
        self
    }

    pub fn convert(&self, input: &str) -> PinyinList {
        let mut string = self.preprocess(input);

        if self.no_words {
            return self.per_char_list(&string);
        }
        if self.as_surname {
            string = self.convert_surname(&string);
        }

        for segment in &DICTIONARY.word_segments {
            string = strtr_segment(&string, segment.pairs(), segment.keys_longest_first());
        }

        self.split(&string)
    }

    pub fn convert_heteronym(&self, input: &str) -> HeteronymCollection {
        let string = self.preprocess(input);
        let map_mode = !self.heteronym_as_list;
        let mut map = HashMap::new();
        let mut list = Vec::new();

        for ch in string.chars() {
            let key = ch.to_string();
            let Some(readings) = DICTIONARY.chars.get(&key) else {
                continue;
            };
            let formatted: Vec<String> = readings
                .iter()
                .map(|p| format_tone(p, self.tone_style, self.yu_spelling))
                .collect();
            let value = if formatted.len() == 1 {
                HeteronymValue::One(formatted[0].clone())
            } else {
                HeteronymValue::Many(formatted)
            };

            if map_mode {
                map.insert(key, value);
            } else {
                list.push(HashMap::from([(key, value)]));
            }
        }

        if map_mode {
            HeteronymCollection::Map(map)
        } else {
            HeteronymCollection::List(list)
        }
    }

    pub fn convert_chars(&self, input: &str) -> HeteronymCollection {
        let string = self.preprocess(input);
        let mut map = HashMap::new();
        for ch in string.chars() {
            let key = ch.to_string();
            let Some(readings) = DICTIONARY.chars.get(&key) else {
                continue;
            };
            if let Some(first) = readings.first() {
                map.insert(
                    key,
                    HeteronymValue::One(format_tone(first, self.tone_style, self.yu_spelling)),
                );
            }
        }
        HeteronymCollection::Map(map)
    }

    fn per_char_list(&self, string: &str) -> PinyinList {
        let mut items = Vec::new();
        for ch in string.chars() {
            let key = ch.to_string();
            let Some(readings) = DICTIONARY.chars.get(&key) else {
                continue;
            };
            if let Some(first) = readings.first() {
                items.push(format_tone(first, self.tone_style, self.yu_spelling));
            }
        }
        PinyinList(items)
    }

    fn convert_surname(&self, name: &str) -> String {
        for (surname, reading) in &DICTIONARY.surnames {
            if name.starts_with(surname) {
                let rest = name
                    .chars()
                    .skip(surname.chars().count())
                    .collect::<String>();
                return format!("{reading}{rest}");
            }
        }
        name.to_owned()
    }

    fn preprocess(&self, input: &str) -> String {
        let mut string = ALPHA_NUM
            .replace_all(input, |caps: &regex::Captures| format!("\t{}", &caps[0]))
            .into_owned();

        if !self.cleanup {
            return string;
        }

        string.retain(|c| self.keep_char(c));
        string
    }

    fn keep_char(&self, c: char) -> bool {
        if c == '\t' {
            return true;
        }
        if c.is_ascii_alphabetic() && self.keep_alpha {
            return true;
        }
        if c.is_ascii_digit() && self.keep_number {
            return true;
        }
        if is_hans(c) {
            return true;
        }
        let s = c.to_string();
        if self.keep_punctuation && PUNCTUATION.is_match(&s) {
            return true;
        }
        if SEPARATOR.is_match(&s) || MARK.is_match(&s) {
            return true;
        }
        false
    }

    fn split(&self, item: &str) -> PinyinList {
        let items: Vec<String> = item
            .split_whitespace()
            .filter(|s| !s.is_empty())
            .map(|s| format_tone(s, self.tone_style, self.yu_spelling))
            .collect();
        PinyinList(items)
    }
}

fn is_hans(c: char) -> bool {
    matches!(
        c as u32,
        0x3007
            | 0x2E80..=0x2FFF
            | 0x3100..=0x312F
            | 0x31A0..=0x31EF
            | 0x3400..=0x4DBF
            | 0x4E00..=0x9FFF
            | 0xF900..=0xFAFF
    )
}

fn strtr_segment(input: &str, pairs: &[(String, String)], keys_longest_first: &[String]) -> String {
    if pairs.is_empty() {
        return input.to_owned();
    }

    let mut out = String::with_capacity(input.len() + 16);
    let mut rest = input;
    while !rest.is_empty() {
        let mut replaced = false;
        for key in keys_longest_first {
            if rest.starts_with(key.as_str())
                && let Some((_, value)) = pairs.iter().find(|(k, _)| k == key)
            {
                out.push_str(value);
                rest = &rest[key.len()..];
                replaced = true;
                break;
            }
        }
        if !replaced {
            let ch = rest.chars().next().unwrap();
            out.push(ch);
            rest = &rest[ch.len_utf8()..];
        }
    }
    out
}

impl Converter {
    /// Paragraph conversion using this converter's tone (overtrue/pinyin `sentence`).
    #[must_use]
    pub fn sentence(&self, text: &str) -> PinyinList {
        self.clone().convert(text)
    }

    /// Like [`Self::sentence`] but keeps all non-Chinese characters (overtrue `fullSentence`).
    #[must_use]
    pub fn full_sentence(&self, text: &str) -> PinyinList {
        self.clone().no_cleanup().convert(text)
    }

    /// Surname-aware name reading (overtrue `name`).
    #[must_use]
    pub fn name(&self, text: &str) -> PinyinList {
        self.clone().surname().convert(text)
    }

    /// Passport spelling (`lyu` / `nyu`); uses [`ToneStyle::None`] regardless of instance tone.
    #[must_use]
    pub fn passport_name(&self, text: &str) -> PinyinList {
        self.clone()
            .surname()
            .yu_to_yu()
            .with_tone_style(ToneStyle::None)
            .convert(text)
    }

    /// Permalink slug (overtrue `permalink`; always toneless).
    pub fn permalink(&self, text: &str, delimiter: &str) -> crate::error::Result<String> {
        crate::error::validate_permalink_delimiter(delimiter)?;
        Ok(self
            .clone()
            .no_punctuation()
            .no_tone()
            .convert(text)
            .join(delimiter))
    }
}

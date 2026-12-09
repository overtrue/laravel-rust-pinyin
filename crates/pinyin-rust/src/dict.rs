use once_cell::sync::Lazy;
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Deserialize)]
struct DictionaryJson {
    word_segments: Vec<Vec<(String, String)>>,
    chars: HashMap<String, Vec<String>>,
    surnames: Vec<(String, String)>,
}

/// One `words-*.php` segment with replacement keys sorted longest-first (PHP `strtr`).
#[derive(Debug)]
pub struct WordSegment {
    pairs: Vec<(String, String)>,
    keys_longest_first: Vec<String>,
}

impl WordSegment {
    pub fn pairs(&self) -> &[(String, String)] {
        &self.pairs
    }

    pub fn keys_longest_first(&self) -> &[String] {
        &self.keys_longest_first
    }
}

pub struct Dictionary {
    pub word_segments: Vec<WordSegment>,
    pub chars: HashMap<String, Vec<String>>,
    pub surnames: Vec<(String, String)>,
}

pub static DICTIONARY: Lazy<Dictionary> = Lazy::new(|| {
    let raw = include_str!("../data/dictionary.json");
    let parsed: DictionaryJson =
        serde_json::from_str(raw).expect("invalid embedded pinyin dictionary JSON");

    let word_segments = parsed
        .word_segments
        .into_iter()
        .map(|pairs| {
            let mut keys_longest_first: Vec<String> =
                pairs.iter().map(|(k, _)| k.clone()).collect();
            keys_longest_first.sort_by_key(|k| std::cmp::Reverse(k.len()));
            WordSegment {
                pairs,
                keys_longest_first,
            }
        })
        .collect();

    Dictionary {
        word_segments,
        chars: parsed.chars,
        surnames: parsed.surnames,
    }
});

use once_cell::sync::Lazy;
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Deserialize)]
struct DictionaryJson {
    word_segments: Vec<Vec<(String, String)>>,
    chars: HashMap<String, Vec<String>>,
    surnames: Vec<(String, String)>,
}

pub struct Dictionary {
    pub word_segments: Vec<Vec<(String, String)>>,
    pub chars: HashMap<String, Vec<String>>,
    pub surnames: Vec<(String, String)>,
}

pub static DICTIONARY: Lazy<Dictionary> = Lazy::new(|| {
    let raw = include_str!("../data/dictionary.json");
    let parsed: DictionaryJson =
        serde_json::from_str(raw).expect("invalid embedded pinyin dictionary JSON");
    Dictionary {
        word_segments: parsed.word_segments,
        chars: parsed.chars,
        surnames: parsed.surnames,
    }
});

use std::collections::HashMap;
use std::fmt;
use std::ops::Index;

use serde::Serialize;

/// List-style pinyin result (sentence, name, abbr, …).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PinyinList(pub Vec<String>);

impl PinyinList {
    #[must_use]
    pub fn join(&self, separator: &str) -> String {
        self.0.join(separator)
    }

    #[must_use]
    pub fn to_vec(&self) -> Vec<String> {
        self.0.clone()
    }
}

impl fmt::Display for PinyinList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.join(" "))
    }
}

impl Index<usize> for PinyinList {
    type Output = str;

    fn index(&self, index: usize) -> &Self::Output {
        &self.0[index]
    }
}

/// Heteronym / per-character map results.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum HeteronymCollection {
    /// Deduplicated map (`heteronym`, `chars`).
    Map(HashMap<String, HeteronymValue>),
    /// One entry per character occurrence (`heteronym_as_list`).
    List(Vec<HashMap<String, HeteronymValue>>),
}

/// Single or multiple readings for one character.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum HeteronymValue {
    One(String),
    Many(Vec<String>),
}

impl HeteronymCollection {
    /// Lookup by Han character (map mode), like PHP `$collection['重']`.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&HeteronymValue> {
        match self {
            Self::Map(map) => map.get(key),
            Self::List(_) => None,
        }
    }

    #[must_use]
    pub fn to_map(&self) -> HashMap<String, HeteronymValue> {
        match self {
            Self::Map(map) => map.clone(),
            Self::List(items) => {
                let mut map = HashMap::new();
                for entry in items {
                    map.extend(entry.clone());
                }
                map
            }
        }
    }
}

impl fmt::Display for HeteronymCollection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Map(map) => {
                let list: Vec<String> = map
                    .values()
                    .flat_map(|v| match v {
                        HeteronymValue::One(s) => vec![s.clone()],
                        HeteronymValue::Many(m) => m.clone(),
                    })
                    .collect();
                write!(f, "{}", list.join(" "))
            }
            Self::List(items) => {
                let list: Vec<String> = items
                    .iter()
                    .flat_map(|m| m.values())
                    .flat_map(|v| match v {
                        HeteronymValue::One(s) => vec![s.clone()],
                        HeteronymValue::Many(m) => m.clone(),
                    })
                    .collect();
                write!(f, "{}", list.join(" "))
            }
        }
    }
}

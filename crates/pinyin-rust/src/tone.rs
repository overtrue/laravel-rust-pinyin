//! Tone styles and syllable formatting (aligned with overtrue/pinyin `ToneStyle`).

/// Pinyin tone output style (overtrue/pinyin 6.x `ToneStyle`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToneStyle {
    /// Tone marks on vowels, for example `nǐ hǎo`.
    #[default]
    Symbol,
    /// No tone marks, for example `ni hao`.
    None,
    /// Tone as trailing digits, for example `ni3 hao3`.
    Number,
}

impl ToneStyle {
    /// Parse a style name (`symbol`, `none`, `number`).
    pub fn parse(style: &str) -> Option<Self> {
        match style.to_ascii_lowercase().as_str() {
            "symbol" => Some(Self::Symbol),
            "none" => Some(Self::None),
            "number" => Some(Self::Number),
            _ => None,
        }
    }
}

/// How bare `ü` is spelled when tones are not shown as symbols.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum YuSpelling {
    /// `lv` (overtrue/pinyin default).
    #[default]
    V,
    /// `lu`.
    U,
    /// `lyu` / `nyu` (passport style).
    Yu,
}

/// Format a syllable in the requested tone style.
pub fn format_tone(pinyin: &str, style: ToneStyle, yu: YuSpelling) -> String {
    if style == ToneStyle::Symbol {
        return pinyin.to_owned();
    }

    let tone_chars: &[(char, char, u8)] = &[
        ('ɑ', 'a', 5),
        ('ü', 'v', 5),
        ('ā', 'a', 1),
        ('ē', 'e', 1),
        ('ī', 'i', 1),
        ('ō', 'o', 1),
        ('ū', 'u', 1),
        ('ǖ', 'v', 1),
        ('á', 'a', 2),
        ('é', 'e', 2),
        ('í', 'i', 2),
        ('ó', 'o', 2),
        ('ú', 'u', 2),
        ('ǘ', 'v', 2),
        ('ǎ', 'a', 3),
        ('ě', 'e', 3),
        ('ǐ', 'i', 3),
        ('ǒ', 'o', 3),
        ('ǔ', 'u', 3),
        ('ǚ', 'v', 3),
        ('à', 'a', 4),
        ('è', 'e', 4),
        ('ì', 'i', 4),
        ('ò', 'o', 4),
        ('ù', 'u', 4),
        ('ǜ', 'v', 4),
    ];

    let mut tones = Vec::new();
    let mut out = String::new();

    for ch in pinyin.chars() {
        let Some(&(_, base, tone)) = tone_chars.iter().find(|(c, _, _)| *c == ch) else {
            out.push(ch);
            continue;
        };

        tones.push(tone);
        if base == 'v' && yu != YuSpelling::V {
            let replacement = match yu {
                YuSpelling::U => "u",
                YuSpelling::Yu => "yu",
                YuSpelling::V => "v",
            };
            out.push_str(replacement);
        } else {
            out.push(base);
        }
    }

    if style == ToneStyle::Number {
        let real: Vec<u8> = tones.into_iter().filter(|t| *t != 5).collect();
        if let Some(&t) = real.first() {
            out.push(char::from(b'0' + t));
        }
        return out;
    }

    out
}

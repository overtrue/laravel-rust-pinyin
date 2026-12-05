//! Golden outputs aligned with overtrue/pinyin 6.x (generated from upstream PHP).

use overtrue_pinyin::{HeteronymValue, Pinyin, ToneStyle};

#[test]
fn sentence_nihao() {
    assert_eq!(
        Pinyin::sentence("你好", ToneStyle::Symbol).to_string(),
        "nǐ hǎo"
    );
}

#[test]
fn sentence_travel_hope() {
    assert_eq!(
        Pinyin::sentence("带着希望去旅行，比到达终点更美好", ToneStyle::Symbol).to_string(),
        "dài zhe xī wàng qù lǚ xíng ， bǐ dào dá zhōng diǎn gèng měi hǎo"
    );
}

#[test]
fn name_surname() {
    assert_eq!(
        Pinyin::name("单某某", ToneStyle::Symbol).to_string(),
        "shàn mǒu mǒu"
    );
}

#[test]
fn name_ouyang() {
    assert_eq!(
        Pinyin::name("欧阳", ToneStyle::Symbol).to_string(),
        "ōu yáng"
    );
}

#[test]
fn name_dandan_dan() {
    assert_eq!(
        Pinyin::name("单单单", ToneStyle::Symbol).to_string(),
        "shàn dān dān"
    );
}

#[test]
fn passport_names_default_tone() {
    assert_eq!(Pinyin::passport_name("吕小布").to_string(), "lyu xiao bu");
    assert_eq!(Pinyin::passport_name("女小花").to_string(), "nyu xiao hua");
}

#[test]
fn permalink() {
    assert_eq!(
        Pinyin::permalink("带着希望去旅行", "-").unwrap(),
        "dai-zhe-xi-wang-qu-lv-xing"
    );
}

#[test]
fn heteronym_chongqing() {
    let het = Pinyin::heteronym("重庆", ToneStyle::Symbol, false);
    match het.get("重").expect("重") {
        HeteronymValue::Many(v) => assert_eq!(v, &["zhòng", "chóng", "tóng"]),
        other => panic!("expected many readings, got {other:?}"),
    }
    match het.get("庆").expect("庆") {
        HeteronymValue::One(s) => assert_eq!(s, "qìng"),
        other => panic!("expected one reading, got {other:?}"),
    }
}

#[test]
fn name_abbr() {
    assert_eq!(Pinyin::name_abbr("欧阳").join("-"), "o-y");
    assert_eq!(Pinyin::name_abbr("单单单").join("-"), "s-d-d");
}

#[test]
fn abbr_preserve_english() {
    assert_eq!(
        Pinyin::abbr_opts("CGV电影院", false, true).join(""),
        "CGVdyy"
    );
}

#[test]
fn abbr_movie_year() {
    assert_eq!(Pinyin::abbr("你好2017！").join(""), "nh2017");
}

#[test]
fn full_sentence_mixed_scripts() {
    assert_eq!(
        Pinyin::full_sentence("ル是片假名，π是希腊字母", ToneStyle::None).to_string(),
        "ル shi pian jia ming ，π shi xi la zi mu"
    );
}

#[test]
fn phrase_strips_punctuation_tokens() {
    assert_eq!(
        Pinyin::phrase("你好，世界", ToneStyle::Symbol).to_string(),
        "nǐ hǎo shì jiè"
    );
}

#[test]
fn chars_common_reading() {
    let chars = Pinyin::chars("重庆", ToneStyle::None);
    match chars.get("重").expect("重") {
        HeteronymValue::One(s) => assert_eq!(s, "zhong"),
        other => panic!("expected one reading, got {other:?}"),
    }
    match chars.get("庆").expect("庆") {
        HeteronymValue::One(s) => assert_eq!(s, "qing"),
        other => panic!("expected one reading, got {other:?}"),
    }
}

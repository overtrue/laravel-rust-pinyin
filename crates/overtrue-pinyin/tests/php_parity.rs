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
fn passport_names() {
    assert_eq!(
        Pinyin::passport_name("吕小布", ToneStyle::None).to_string(),
        "lyu xiao bu"
    );
    assert_eq!(
        Pinyin::passport_name("女小花", ToneStyle::None).to_string(),
        "nyu xiao hua"
    );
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
    let map = Pinyin::heteronym("重庆", ToneStyle::Symbol, false).to_map();
    match map.get("重").unwrap() {
        HeteronymValue::Many(v) => {
            assert_eq!(v, &["zhòng", "chóng", "tóng"]);
        }
        other => panic!("expected many readings, got {other:?}"),
    }
    match map.get("庆").unwrap() {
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
fn full_sentence_mixed_scripts() {
    assert_eq!(
        Pinyin::full_sentence("ル是片假名，π是希腊字母", ToneStyle::None).to_string(),
        "ル shi pian jia ming ，π shi xi la zi mu"
    );
}

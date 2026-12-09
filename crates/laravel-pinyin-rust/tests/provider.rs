use laravel::foundation::Application;
use laravel_pinyin_rust::{Pinyin, ToneStyle};
use pinyin_rust::Converter;

mod common;
use common::create;

#[laravel::test(app = create)]
async fn provider_registers_converter_with_configured_tone(app: Application) {
    let converter = app.resolve::<Converter>().await;
    assert_eq!(converter.sentence("你好").to_string(), "ni hao");
    assert_eq!(
        converter.sentence("你好").to_string(),
        Pinyin::sentence("你好", ToneStyle::None).to_string()
    );
    assert_eq!(
        converter.passport_name("吕小布").to_string(),
        Pinyin::passport_name("吕小布").to_string()
    );
}

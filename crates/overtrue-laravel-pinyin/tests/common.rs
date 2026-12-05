use laravel::foundation::{Application, ApplicationBuilder};
use overtrue_laravel_pinyin::OvertruePinyinServiceProvider;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("PINYIN_TONE_STYLE", "none")])
        .with_providers(|providers| {
            providers.add(OvertruePinyinServiceProvider);
        })
}

pub fn create() -> Application {
    configure().create()
}

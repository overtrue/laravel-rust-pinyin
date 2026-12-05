use laravel::config::{Config, Env};
use laravel::container::{Container, Registrar};
use laravel::foundation::ServiceProvider;

use crate::config::OvertruePinyinConfig;
use overtrue_pinyin::Converter;

/// Registers Overtrue Pinyin config discovery and the shared [`Converter`].
pub struct OvertruePinyinServiceProvider;

impl ServiceProvider for OvertruePinyinServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.singleton(|app| async move {
            let section = app.config().section::<OvertruePinyinConfig>();
            Ok(Converter::default().with_tone_style(section.tone_style()))
        });
    }

    async fn boot(&self, _app: &Container) -> laravel::Result<()> {
        Ok(())
    }
}

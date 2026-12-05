# overtrue / Laravel Rust Pinyin

Chinese → pinyin for [Laravel Rust](https://laravel.com/rust) (`laravel-rust` **0.2.x**), aligned with [overtrue/pinyin](https://github.com/overtrue/pinyin) **6.x**. Framework-agnostic core plus a thin service provider. No autodiscovery, no facades—use `Inject<Converter>` (alias `PinyinGateway`) in handlers. Dictionary lineage matches overtrue/pinyin ([mozillazg/pinyin-data](https://github.com/mozillazg/pinyin-data)); see [`crates/overtrue-pinyin/data/README.md`](crates/overtrue-pinyin/data/README.md).

## Crates

| Crate | Role |
| --- | --- |
| `overtrue-pinyin` | Conversion API, vendored dictionary, `PinyinList` / `HeteronymCollection` |
| `overtrue-laravel-pinyin` | `OvertruePinyinServiceProvider`, `Section` config, container `Converter` |

## Install

Rust **≥ 1.99**. Pin the framework:

```toml
laravel-rust = { version = "=0.2.0", default-features = false }
```

```bash
cargo add overtrue-laravel-pinyin --no-default-features
```

Register in `src/app.rs`:

```rust
use overtrue_laravel_pinyin::OvertruePinyinServiceProvider;

Application::configure()
    .with_providers(|providers| {
        providers.add(OvertruePinyinServiceProvider);
    })
```

## Configuration

| Env | Default | Meaning |
| --- | --- | --- |
| `PINYIN_TONE_STYLE` | `symbol` | Default tone for the injected `Converter`: `symbol` \| `none` \| `number` |

Per-request overrides: use [`overtrue_pinyin::Pinyin`] helpers with an explicit [`ToneStyle`], or clone the injected converter with `.with_tone_style(...)`.

## Usage

```rust
use laravel::container::Inject;
use overtrue_laravel_pinyin::PinyinGateway;
use overtrue_pinyin::{Pinyin, ToneStyle};

async fn title(pinyin: Inject<PinyinGateway>) -> String {
    pinyin.sentence("带着希望去旅行").to_string()
}

async fn slug() -> laravel::Result<String> {
    Ok(Pinyin::permalink("带着希望去旅行", "-")?)
}
```

### Tone styles

| `ToneStyle` | Example |
| --- | --- |
| `Symbol` (default) | `nǐ hǎo` |
| `None` | `ni hao` |
| `Number` | `ni3 hao3` |

### Core API (also available without Laravel)

```rust
use overtrue_pinyin::{Pinyin, ToneStyle};

Pinyin::sentence("你好", ToneStyle::Symbol);
Pinyin::full_sentence("ル是片假名，π是希腊字母", ToneStyle::None);
Pinyin::name("单某某", ToneStyle::Symbol);
Pinyin::passport_name("吕小布"); // default ToneStyle::None → lyu xiao bu
Pinyin::heteronym("重庆", ToneStyle::Symbol, false).get("重");
Pinyin::permalink("带着希望去旅行", "-")?;
```

`PinyinList`: `Display` (space-separated syllables), `.join(sep)`, `.to_vec()`, `[usize]`.

Also mirrors overtrue/pinyin `phrase`, `chars`, `heteronym_as_list`, and `Converter` builder flags (`yu_to_v`, `surname`, …).

### Core only

```bash
cargo add overtrue-pinyin
```

## Deviations from PHP (intentional)

| PHP | Rust | Why |
| --- | --- | --- |
| Memory / cached / smart converter strategies | Single lazy-loaded dictionary | Simpler v1; typical web memory profile |
| `permalink` throws | `Result<String>` | Idiomatic errors |
| `Collection::map` | `join` / `to_vec` / `serde` | Rust collections |
| `bin/pinyin` CLI | Not shipped | Library + Laravel integration |
| Static `Pinyin::` class | `Pinyin` + `Converter` builder | No facades; Laravel uses `Inject<Converter>` |

## Agents

See **[AGENTS.md](AGENTS.md)**. Parity tests: `crates/overtrue-pinyin/tests/php_parity.rs`. Regenerate data: `tools/gen_dictionary.php`.

## License

MIT — [LICENSE](LICENSE).
# Laravel Rust Pinyin

[![CI](https://github.com/overtrue/laravel-rust-pinyin/actions/workflows/ci.yml/badge.svg)](https://github.com/overtrue/laravel-rust-pinyin/actions/workflows/ci.yml)

Chinese → pinyin for [Laravel Rust](https://laravel.com/rust), with APIs aligned to [overtrue/pinyin](https://github.com/overtrue/pinyin) **6.x** (tone styles, surnames, passport spellings, heteronyms, permalink, abbr).

**Crates**

| Crate | Role |
| --- | --- |
| `overtrue-pinyin` | Framework-agnostic core |
| `overtrue-laravel-pinyin` | Service provider, config, dependency injection |

Dictionary data is vendored from the same lineage as overtrue/pinyin ([mozillazg/pinyin-data](https://github.com/mozillazg/pinyin-data)); see [`crates/overtrue-pinyin/data/README.md`](crates/overtrue-pinyin/data/README.md).

## Install (Laravel Rust app)

```bash
cargo add overtrue-laravel-pinyin --no-default-features
```

Register the provider in `src/app.rs` (no package autodiscovery):

```rust
use overtrue_laravel_pinyin::OvertruePinyinServiceProvider;

Application::configure()
    // ...
    .with_providers(|providers| {
        providers.add(OvertruePinyinServiceProvider);
    })
```

Optional default tone via environment (`symbol` | `none` | `number`):

```env
PINYIN_TONE_STYLE=symbol
```

## Usage in handlers

Inject the shared converter (respects `PINYIN_TONE_STYLE` for plain `convert` calls):

```rust
use laravel::container::Inject;
use overtrue_laravel_pinyin::PinyinGateway;
use overtrue_pinyin::{Pinyin, ToneStyle};

async fn show_title(pinyin: Inject<PinyinGateway>) -> String {
    // Default tone from config:
    pinyin.convert("带着希望去旅行").to_string()
}

async fn slug() -> laravel::Result<String> {
  // Explicit tone / static helpers (overtrue/pinyin-style):
  let text = Pinyin::sentence("你好", ToneStyle::Symbol).to_string();
  let slug = Pinyin::permalink("带着希望去旅行", "-")?;
  Ok(format!("{text} / {slug}"))
}
```

### Tone styles

| Style | Example |
| --- | --- |
| `ToneStyle::Symbol` (default) | `nǐ hǎo` |
| `ToneStyle::None` | `ni hao` |
| `ToneStyle::Number` | `ni3 hao3` |

### Common operations (core API)

```rust
use overtrue_pinyin::{Pinyin, ToneStyle};

let _ = Pinyin::sentence("带着希望去旅行，比到达终点更美好", ToneStyle::Symbol);
let _ = Pinyin::full_sentence("ル是片假名，π是希腊字母", ToneStyle::None);
let _ = Pinyin::name("单某某", ToneStyle::Symbol);
let _ = Pinyin::passport_name("吕小布", ToneStyle::None);
let _ = Pinyin::permalink("带着希望去旅行", "-").unwrap(); // dai-zhe-xi-wang-qu-lv-xing
let _ = Pinyin::abbr_opts("CGV电影院", false, true).join(""); // CGVdyy
let _ = Pinyin::name_abbr("单单单").join("-"); // s-d-d
let het = Pinyin::heteronym("重庆", ToneStyle::Symbol, false);
```

`PinyinList` implements `Display` (space-separated, like PHP `Collection::__toString`), plus `.join(sep)`, `.to_vec()`, and `[index]` access.

### Name / passport / heteronym notes

- **`name` / `name_abbr`**: first segment uses the surname dictionary (e.g. 单某某 → `shàn mǒu mǒu`).
- **`passport_name`**: `ü` → `yu` spellings (`lyu`, `nyu`, …) per Chinese passport rules; default tone in PHP is `none` — pass `ToneStyle::None` in Rust.
- **`heteronym`**: map of character → all readings; pass `as_list: true` for one entry per occurrence (PHP `heteronymAsList`).

### Core only (no Laravel)

```bash
cargo add overtrue-pinyin
```

```rust
use overtrue_pinyin::{Pinyin, ToneStyle};

println!("{}", Pinyin::sentence("你好", ToneStyle::Symbol));
```

## For coding agents

- Read **[AGENTS.md](AGENTS.md)** before editing this repo.
- Parity tests live in `crates/overtrue-pinyin/tests/php_parity.rs`; extend them when changing conversion behavior.
- Regenerate dictionary JSON only via `tools/gen_dictionary.php` after updating upstream overtrue/pinyin data.

## License

MIT — see [LICENSE](LICENSE).
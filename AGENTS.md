# Agent guide — overtrue/laravel-rust-pinyin

## Goal

**overtrue/pinyin 6.x** behavior in Rust for Laravel Rust: `overtrue-pinyin` (core) + `overtrue-laravel-pinyin` (provider).

## Layout

```
crates/overtrue-pinyin/           # dictionary in data/dictionary.json
crates/overtrue-laravel-pinyin/   # OvertruePinyinServiceProvider, PINYIN_TONE_STYLE
```

## Rules

1. Crates: **`overtrue-pinyin`**, **`overtrue-laravel-pinyin`** only.
2. **`laravel-rust = "=0.2.0"`**, `default-features = false`.
3. Register `OvertruePinyinServiceProvider` via `with_providers` (no autodiscovery).
4. Handlers: `Inject<PinyinGateway>` → `.sentence()` / `.name()`; overrides via `Pinyin::*` + `ToneStyle`.
5. Dictionary: regenerate with `PINYIN_PHP_DATA=... php tools/gen_dictionary.php` → `data/dictionary.json` (from overtrue/pinyin `data/*.php`).
6. Before push: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
7. MSRV **1.99**, edition **2024**.

## Tests

- `crates/overtrue-pinyin/tests/php_parity.rs` — classic README / upstream examples (你好, travel sentence, 单某某, passport, 重庆 heteronym, 欧阳 / 单单单, full_sentence, …).
- `crates/overtrue-laravel-pinyin/tests/` — `#[laravel::test(app = create)]`.

## Documented deviations vs PHP

- No memory/cache/smart strategies (one lazy dictionary load).
- `permalink` → `Result`.
- No `bin/pinyin` CLI.
- `Pinyin` + `Converter` instead of a static facade; `phrase` / `chars` kept because they exist in overtrue/pinyin 6.x.
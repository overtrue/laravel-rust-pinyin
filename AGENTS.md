# Agent guide — overtrue/laravel-rust-pinyin

## Goal

**overtrue/pinyin 6.x** behavior in Rust for Laravel Rust: `pinyin-rust` (core) + `laravel-pinyin-rust` (provider).

## Layout

```
crates/pinyin-rust/           # dictionary in data/dictionary.json
crates/laravel-pinyin-rust/   # OvertruePinyinServiceProvider, PINYIN_TONE_STYLE
```

## Rules

1. Published crate names: **`pinyin-rust`**, **`laravel-pinyin-rust`** (lib crates: `pinyin_rust`, `laravel_pinyin_rust`). Do not use `laravel-rust-*` or other official-looking `laravel-*` crate names on crates.io.
2. **`laravel-rust = "=0.2.0"`**, `default-features = false`.
3. Register `OvertruePinyinServiceProvider` via `with_providers` (no autodiscovery).
4. Handlers: `Inject<PinyinGateway>` → `.sentence()` / `.name()`; overrides via `Pinyin::*` + `ToneStyle`.
5. Dictionary: regenerate with `PINYIN_PHP_DATA=... php tools/gen_dictionary.php` → `crates/pinyin-rust/data/dictionary.json`.
6. Before push: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
7. MSRV **1.99**, edition **2024**.

## Tests

- `crates/pinyin-rust/tests/php_parity.rs` — classic README / upstream examples.
- `crates/laravel-pinyin-rust/tests/` — `#[laravel::test(app = create)]`.

## Documented deviations vs PHP

- No memory/cache/smart strategies (one lazy dictionary load).
- `permalink` → `Result`.
- No `bin/pinyin` CLI.
- `Pinyin` + `Converter` instead of a static facade; `phrase` / `chars` kept because they exist in overtrue/pinyin 6.x.
# Agent guide — overtrue/laravel-rust-pinyin

## Goal

Ship **overtrue/pinyin 6.x–compatible** Chinese→pinyin APIs for Laravel Rust: a framework-agnostic core crate plus a thin Laravel integration.

## Workspace layout

```
crates/overtrue-pinyin/           # no laravel dependency; dictionary in data/
crates/overtrue-laravel-pinyin/   # ServiceProvider, Section config, DI
```

## Hard rules

1. Crate names **`overtrue-pinyin`** and **`overtrue-laravel-pinyin`** only — never `laravel-rust-*` or bare `laravel-*`.
2. Laravel crate: **`laravel-rust = "=0.2.0"`**, `default-features = false`.
3. No autodiscovery: apps register `OvertruePinyinServiceProvider` via `with_providers`.
4. Prefer `Inject<Converter>` (alias `PinyinGateway`) in handlers; per-call tone via `Pinyin::sentence(text, tone)` when overriding config defaults.
5. Dictionary changes: regenerate `crates/overtrue-pinyin/data/dictionary.json` with `tools/gen_dictionary.php` (document source in `data/README.md`).
6. Before push: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
7. Rust toolchain **≥ 1.99** (`rust-toolchain.toml`).

## Testing

- Core parity: `crates/overtrue-pinyin/tests/php_parity.rs` (README examples from overtrue/pinyin).
- Laravel: `#[laravel::test(app = create)]` in `crates/overtrue-laravel-pinyin/tests/`.

## Intentional v1 gaps vs PHP

- No converter memory/cache/smart strategies (single in-memory dictionary load).
- No CLI `bin/pinyin` (library + Laravel only).
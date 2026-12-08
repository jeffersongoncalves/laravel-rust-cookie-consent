![Laravel Rust Cookie Consent](banners/laravel-rust-cookie-consent.png)

# Laravel Rust Cookie Consent

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-cookie-consent?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-cookie-consent/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-cookie-consent/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-cookie-consent/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-cookie-consent?style=flat-square)](LICENSE.md)

Cookie consent banner for [Laravel for Rust](https://laravel.com/rust), configured from the database: a simple allow/deny banner ([cookieconsent](https://github.com/osano/cookieconsent)) or per-category preferences ([vanilla-cookieconsent](https://github.com/orestbida/cookieconsent)), Google Consent Mode v2, script blocking per category, Global Privacy Control, privacy ledger recording and a cookie policy table.

The settings are stored with [laravel-rust-settings](https://github.com/jeffersongoncalves/laravel-rust-settings), in the same rows as the PHP package (group `cookie_consent`).

Rust port of [jeffersongoncalves/laravel-cookie-consent](https://github.com/jeffersongoncalves/laravel-cookie-consent).

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
jeffersongoncalves-laravel-rust-cookie-consent = "0.1"
jeffersongoncalves-laravel-rust-settings = "0.1"
```

Add `laravel_rust_settings::SettingsServiceProvider` to your providers (it creates the `settings` table).

## Usage

```rust
use laravel_rust_cookie_consent::{CookieConsentSettings, Page, body, head};

let settings = laravel_rust_settings::get::<CookieConsentSettings>().await?;
let nonce = laravel::view::csp_nonce();
let page = Page { installed: &["gtag", "crisp"], ..Page::default() };

let in_head = head(&settings, nonce.as_deref());       // stylesheet + Consent Mode defaults
let end_of_body = body(&settings, &page, nonce.as_deref());
```

Put `head` before any Google tag, `body` at the end of `<body>`.

## Settings

| Setting | Default | |
|---|---|---|
| `mode` | `banner` | `banner` (allow/deny) or `categories` (analytics, marketing, functionality) |
| `kind` (`type` column) | `info` | `info`, `opt-in` or `opt-out` |
| `consent_mode` | `false` | Google Consent Mode v2 `default` + `update` signals |
| `block_scripts` | `false` | Hold the analytics/chat scripts until their category is allowed |
| `script_categories` | `{}` | Category override per script id; `""` never blocks it |
| `honor_gpc` | `false` | A Global Privacy Control signal refuses the marketing category |
| `content_*` | `None` | Banner text; `None` uses `Texts` |
| `content_href` | `None` | "Learn more" link; `None` hides it |
| colors, `position`, `theme`, CDN URLs | as in the PHP package | |

## Blocking scripts

The tag crates (laravel-rust-gtag, -pixel, -hotjar, -crisp, ...) don't depend on this crate. Wrap their HTML with `hold` to keep it as `type="text/plain" data-category="…"` until the visitor allows its category:

```rust
let tag = settings.hold("pixel", &laravel_rust_pixel::render().await?);
```

`CATALOG` lists every script id with its category and cookies. With `consent_mode` on, `gtag` and `gtm` are never held (Consent Mode drives them).

## Privacy ledgers

Pass the ledgers your app has (laravel-lgpd-consent style endpoints) and each choice is posted to them, retried until the server confirms:

```rust
let ledgers = [Ledger {
    url: "/lgpd-consent".into(),
    key: "lgpd_consent_pending".into(),
    kind: "consent".into(),      // or "opt_out" with rights
    rights: vec![],
    cookie: "lgpd_consent_id".into(),
}];
let page = Page { ledgers: &ledgers, csrf_token: Some(&token), ..Page::default() };
```

## Cookie policy

```rust
use laravel_rust_cookie_consent::{Policy, policy};

let table = policy(&settings, &page, &Policy::default()); // session cookie, consent cookie, ledgers, installed scripts
```

`Policy` takes the session cookie name and lifetime plus your own `CookieRow`s.

## Translations

`Texts::default()` is English. The PHP package ships 30 locales; build a `Texts` with your own strings for other languages and pass it in `Page`.

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).

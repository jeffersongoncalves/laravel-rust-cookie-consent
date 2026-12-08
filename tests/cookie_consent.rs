use laravel_rust_cookie_consent::{
    CookieConsentSettings, CookieRow, Ledger, Page, Policy, body, head, humanize, policy,
};

fn blocking() -> CookieConsentSettings {
    CookieConsentSettings {
        block_scripts: true,
        ..CookieConsentSettings::default()
    }
}

#[test]
fn holds_scripts_by_category() {
    let off = CookieConsentSettings::default();
    assert_eq!(off.script_attributes("gtag"), "");

    let mut settings = blocking();
    assert_eq!(
        settings.script_attributes("pixel"),
        r#" type="text/plain" data-category="marketing""#
    );
    assert_eq!(settings.script_attributes("plausible"), "");
    assert_eq!(
        settings.hold("crisp", "<script src=\"x.js\"></script>"),
        r#"<script type="text/plain" data-category="functionality" src="x.js"></script>"#
    );

    settings.consent_mode = true;
    assert_eq!(
        settings.script_attributes("gtag"),
        "",
        "consent mode drives Google tags"
    );
    settings
        .script_categories
        .insert("hotjar".into(), "marketing".into());
    settings
        .script_categories
        .insert("clarity".into(), String::new());
    assert_eq!(settings.category("hotjar"), Some("marketing"));
    assert_eq!(settings.category("clarity"), None);

    assert_eq!(settings.categories_in_use(&[]), ["analytics", "marketing"]);
    assert_eq!(
        settings.categories_in_use(&["crisp", "plausible"]),
        ["functionality"]
    );
}

#[test]
fn deserializes_the_php_rows() {
    let mut row = serde_json::to_value(CookieConsentSettings::default()).unwrap();
    assert_eq!(row["type"], "info");
    assert!(row.get("kind").is_none());
    row["type"] = "opt-in".into();
    row["content_header"] = "Hi".into();
    let settings: CookieConsentSettings = serde_json::from_value(row).unwrap();
    assert_eq!(settings.kind, "opt-in");
    assert_eq!(settings.content_header.as_deref(), Some("Hi"));
}

#[test]
fn renders_the_banner_mode() {
    let settings = CookieConsentSettings {
        consent_mode: true,
        content_href: Some("/privacy".into()),
        ..blocking()
    };
    let head = head(&settings, Some("n"));
    assert!(head.contains("cookieconsent.min.css"));
    assert!(head.contains(r#"<script nonce="n">"#));
    assert!(head.contains("window.cookieConsentMode('default');"));
    assert!(head.contains(r#"})("info", "banner", false);"#));

    let ledgers = [Ledger {
        url: "/lgpd-consent".into(),
        key: "lgpd_consent_pending".into(),
        kind: "consent".into(),
        rights: vec![],
        cookie: "lgpd_consent_id".into(),
    }];
    let page = Page {
        ledgers: &ledgers,
        csrf_token: Some("tok"),
        ..Page::default()
    };
    let html = body(&settings, &page, None);
    assert!(html.starts_with(
        "<script src=\"https://cdn.jsdelivr.net/npm/cookieconsent@3/build/cookieconsent.min.js\""
    ));
    assert!(html.contains("window.cookieConsentActivate = function"));
    assert!(html.contains(r#"var privacyLedgers = [{"url":"/lgpd-consent","key":"lgpd_consent_pending","kind":"consent","rights":[]}]"#));
    assert!(html.contains(r#"headers['X-CSRF-TOKEN'] = "tok";"#));
    assert!(html.contains(r#""header":"Cookies used on the website!""#));
    assert!(html.contains(r#""showLink":true"#));
    assert!(html.contains("window.cookieConsentMode('update', status);"));
    assert!(html.contains("window.cookieconsent.initialise(cookieConsentConfig);"));
    assert!(!html.contains("CookieConsent.run"));
}

#[test]
fn renders_the_categories_mode() {
    let settings = CookieConsentSettings {
        mode: "categories".into(),
        kind: "opt-in".into(),
        position: "bottom".into(),
        content_message: Some("We <3 cookies".into()),
        ..blocking()
    };
    let page = Page {
        installed: &["gtag", "crisp"],
        ..Page::default()
    };
    assert!(head(&settings, None).contains("vanilla-cookieconsent@3.1.0/dist/cookieconsent.css"));
    let html = body(&settings, &page, None);
    assert!(html.contains("cookieconsent.umd.js"));
    assert!(html.contains(r#"var categories = ["analytics","functionality"];"#));
    assert!(html.contains(r#""mode":"opt-in""#));
    assert!(html.contains(r#""position":"bottom center""#));
    // escaped for HTML (the modal renders it as markup), then for the script
    assert!(html.contains("lt;3 cookies"));
    assert!(!html.contains("We <3"));
    assert!(html.contains(r#""linkedCategory":"necessary""#));
    assert!(html.contains("window.CookieConsent.run(config);"));
    assert!(html.contains(
        "if (!window.CookieConsent.validConsent()) window.cookieConsentActivate(initial);"
    ));
    assert!(!html.contains("privacyLedgers"));
}

#[test]
fn renders_the_policy_table() {
    let settings = CookieConsentSettings {
        mode: "categories".into(),
        ..CookieConsentSettings::default()
    };
    let page = Page {
        installed: &["matomo", "plausible"],
        ..Page::default()
    };
    let html = policy(
        &settings,
        &page,
        &Policy {
            cookies: vec![CookieRow {
                name: "theme".into(),
                provider: "Acme".into(),
                purpose: "Remembers the theme.".into(),
                lifetime: "session".into(),
                category: "functionality".into(),
            }],
            ..Policy::default()
        },
    );
    assert!(html.contains("<td><code>laravel_session</code></td>"));
    assert!(html.contains("<td>2 hours</td>"));
    assert!(html.contains("<td><code>cc_cookie</code></td>"));
    assert!(html.contains("<td><code>_pk_id.&lt;site-id&gt;</code></td>"));
    assert!(html.contains("<td>1 year 1 month</td>"));
    assert!(html.contains("<h3>Functionality</h3>"));
    assert!(html.contains("<td>Session</td>"));
    assert!(!html.contains("<h3>Marketing</h3>"));
    assert!(html.contains("data-cc=\"show-preferencesModal\""));

    assert_eq!(humanize("2 years", "Session"), "2 years");
    assert_eq!(humanize("1 day", "Session"), "1 day");
    assert_eq!(humanize("90 minutes", "Session"), "1 hour 30 minutes");
}

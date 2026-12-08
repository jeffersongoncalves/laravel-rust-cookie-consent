//! Cookie consent banner for Laravel for Rust, configured from the database: a simple
//! allow/deny banner (cookieconsent) or per-category preferences (vanilla-cookieconsent),
//! Google Consent Mode v2, script blocking per category, Global Privacy Control, privacy
//! ledger recording and a cookie policy table.

use std::collections::BTreeMap;

use laravel_rust_settings::Settings;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// Cookie categories a script can wait for.
pub const CATEGORIES: [&str; 3] = ["analytics", "marketing", "functionality"];

/// Google tags already follow the banner through Consent Mode when it is on.
const CONSENT_MODE_AWARE: [&str; 2] = ["gtag", "gtm"];

/// A script of the jeffersongoncalves analytics/chat crates.
#[derive(Debug, Clone, Copy)]
pub struct Script {
    pub id: &'static str,
    pub provider: &'static str,
    /// `None`: sets no cookies, never blocked by default.
    pub category: Option<&'static str>,
    /// `(name, lifetime, purpose key)`; lifetime like `"2 years"`, `"30 minutes"` or `"session"`.
    pub cookies: &'static [(&'static str, &'static str, &'static str)],
}

const fn script(
    id: &'static str,
    provider: &'static str,
    category: Option<&'static str>,
    cookies: &'static [(&'static str, &'static str, &'static str)],
) -> Script {
    Script {
        id,
        provider,
        category,
        cookies,
    }
}

/// The scripts of the analytics and chat crates, with their category and cookies.
pub const CATALOG: [Script; 17] = [
    script(
        "gtag",
        "Google Analytics",
        Some("analytics"),
        &[
            ("_ga", "2 years", "visitors"),
            ("_ga_<container-id>", "2 years", "visitors"),
        ],
    ),
    script("gtm", "Google Tag Manager", Some("marketing"), &[]),
    script(
        "pixel",
        "Meta Pixel",
        Some("marketing"),
        &[("_fbp", "3 months", "ads")],
    ),
    script(
        "clarity",
        "Microsoft Clarity",
        Some("analytics"),
        &[
            ("_clck", "1 year", "recordings"),
            ("_clsk", "1 day", "recordings"),
            ("CLID", "1 year", "recordings"),
        ],
    ),
    script(
        "hotjar",
        "Hotjar",
        Some("analytics"),
        &[
            ("_hjSessionUser_<site-id>", "1 year", "recordings"),
            ("_hjSession_<site-id>", "30 minutes", "recordings"),
        ],
    ),
    script(
        "mixpanel",
        "Mixpanel",
        Some("analytics"),
        &[("mp_<token>_mixpanel", "1 year", "product")],
    ),
    script(
        "amplitude",
        "Amplitude",
        Some("analytics"),
        &[("AMP_<api-key>", "1 year", "product")],
    ),
    script(
        "matomo",
        "Matomo",
        Some("analytics"),
        &[
            ("_pk_id.<site-id>", "13 months", "visitors"),
            ("_pk_ses.<site-id>", "30 minutes", "visitors"),
        ],
    ),
    script(
        "crisp",
        "Crisp",
        Some("functionality"),
        &[("crisp-client/session/<website-id>", "6 months", "chat")],
    ),
    script(
        "tawk-to",
        "Tawk.to",
        Some("functionality"),
        &[
            ("__tawkuuid", "6 months", "chat"),
            ("TawkConnectionTime", "session", "chat"),
        ],
    ),
    script("plausible", "Plausible", None, &[]),
    script("fathom", "Fathom", None, &[]),
    script("simple-analytics", "Simple Analytics", None, &[]),
    script("pirsch", "Pirsch", None, &[]),
    script(
        "cloudflare-web-analytics",
        "Cloudflare Web Analytics",
        None,
        &[],
    ),
    script("goatcounter", "GoatCounter", None, &[]),
    script("umami", "Umami", None, &[]),
];

/// The `cookie_consent` settings group, in the same rows as the PHP package.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CookieConsentSettings {
    pub css_url: String,
    pub js_url: String,
    /// The text fields are `None` by default: `None` renders the [`Texts`] value.
    pub content_header: Option<String>,
    pub content_message: Option<String>,
    pub content_dismiss: Option<String>,
    pub content_allow: Option<String>,
    pub content_deny: Option<String>,
    pub content_link: Option<String>,
    /// `None` hides the "learn more" link.
    pub content_href: Option<String>,
    pub content_close: String,
    pub content_target: String,
    pub content_policy: Option<String>,
    pub popup_background: String,
    pub popup_text: String,
    pub popup_link: String,
    pub button_background: String,
    pub button_border: String,
    pub button_text: String,
    pub highlight_background: String,
    pub highlight_border: String,
    pub highlight_text: String,
    pub position: String,
    pub theme: String,
    /// cookieconsent compliance type: `info`, `opt-in` or `opt-out`.
    #[serde(rename = "type")]
    pub kind: String,
    /// Push Google Consent Mode v2 signals (default + update) to the dataLayer.
    pub consent_mode: bool,
    /// `banner` (one allow/deny choice) or `categories` (a choice per cookie category).
    pub mode: String,
    /// Hold the analytics/chat scripts until their category is allowed.
    pub block_scripts: bool,
    /// Category override per script id: `analytics`, `marketing`, `functionality`, or `""` to
    /// never block it.
    pub script_categories: BTreeMap<String, String>,
    /// Treat a Global Privacy Control signal as a refusal of the marketing category.
    pub honor_gpc: bool,
    pub preferences_css_url: String,
    pub preferences_js_url: String,
}

impl Default for CookieConsentSettings {
    fn default() -> Self {
        let s = |v: &str| v.to_owned();
        Self {
            css_url: s("https://cdn.jsdelivr.net/npm/cookieconsent@3/build/cookieconsent.min.css"),
            js_url: s("https://cdn.jsdelivr.net/npm/cookieconsent@3/build/cookieconsent.min.js"),
            content_header: None,
            content_message: None,
            content_dismiss: None,
            content_allow: None,
            content_deny: None,
            content_link: None,
            content_href: None,
            content_close: s("&#x274c;"),
            content_target: s("_blank"),
            content_policy: None,
            popup_background: s("#696969"),
            popup_text: s("#FFFFFF"),
            popup_link: s("#FFFFFF"),
            button_background: s("transparent"),
            button_border: s("#f8e71c"),
            button_text: s("#f8e71c"),
            highlight_background: s("#f8e71c"),
            highlight_border: s("#f8e71c"),
            highlight_text: s("#000000"),
            position: s("bottom-left"),
            theme: s("block"),
            kind: s("info"),
            consent_mode: false,
            mode: s("banner"),
            block_scripts: false,
            script_categories: BTreeMap::new(),
            honor_gpc: false,
            preferences_css_url: s(
                "https://cdn.jsdelivr.net/npm/vanilla-cookieconsent@3.1.0/dist/cookieconsent.css",
            ),
            preferences_js_url: s(
                "https://cdn.jsdelivr.net/npm/vanilla-cookieconsent@3.1.0/dist/cookieconsent.umd.js",
            ),
        }
    }
}

impl Settings for CookieConsentSettings {
    const GROUP: &'static str = "cookie_consent";
}

impl CookieConsentSettings {
    fn categories_mode(&self) -> bool {
        self.mode == "categories"
    }

    /// The category of a script regardless of blocking: the override first, then the catalog.
    #[must_use]
    pub fn assigned(&self, id: &str) -> Option<&str> {
        if let Some(category) = self.script_categories.get(id) {
            return CATEGORIES.iter().copied().find(|c| c == category);
        }
        CATALOG.iter().find(|s| s.id == id).and_then(|s| s.category)
    }

    /// The category a script waits for, or `None` when it runs right away.
    #[must_use]
    pub fn category(&self, id: &str) -> Option<&str> {
        if !self.block_scripts || (self.consent_mode && CONSENT_MODE_AWARE.contains(&id)) {
            return None;
        }
        self.assigned(id)
    }

    /// ` type="text/plain" data-category="…"` for a held script, `""` otherwise.
    #[must_use]
    pub fn script_attributes(&self, id: &str) -> String {
        self.category(id)
            .map(|category| format!(r#" type="text/plain" data-category="{}""#, e(category)))
            .unwrap_or_default()
    }

    /// Hold the `<script>` tags of a tag crate's HTML until its category is allowed
    /// (`hold("gtag", &laravel_rust_gtag::render())`).
    #[must_use]
    pub fn hold(&self, id: &str, html: &str) -> String {
        let attributes = self.script_attributes(id);
        if attributes.is_empty() {
            return html.to_owned();
        }
        html.replace("<script", &format!("<script{attributes}"))
    }

    /// Categories offered in the preferences modal: those of the installed scripts, or
    /// analytics and marketing when none is installed.
    #[must_use]
    pub fn categories_in_use(&self, installed: &[&str]) -> Vec<&'static str> {
        let used: Vec<&str> = installed
            .iter()
            .filter_map(|id| self.assigned(id))
            .collect();
        CATEGORIES
            .into_iter()
            .filter(|c| {
                if used.is_empty() {
                    *c != "functionality"
                } else {
                    used.contains(c)
                }
            })
            .collect()
    }
}

/// The interface text. `Default` is English; build your own for other locales.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Texts {
    pub header: String,
    pub message: String,
    pub dismiss: String,
    pub allow: String,
    pub deny: String,
    pub link: String,
    pub policy: String,
    pub manage: String,
    pub preferences_title: String,
    pub save: String,
    pub close: String,
    /// `(title, description)` per category, `necessary` included.
    pub categories: BTreeMap<String, (String, String)>,
    pub columns: [String; 4],
    pub session: String,
    pub this_site: String,
    pub change: String,
    /// Cookie purposes keyed as in [`Script::cookies`], plus `session`, `xsrf`, `consent`, `ledger`.
    pub purposes: BTreeMap<String, String>,
}

impl Default for Texts {
    fn default() -> Self {
        let s = |v: &str| v.to_owned();
        let map = |pairs: &[(&str, &str)]| pairs.iter().map(|(k, v)| (s(k), s(v))).collect();
        Self {
            header: s("Cookies used on the website!"),
            message: s("This website uses cookies to ensure you get the best experience on our website."),
            dismiss: s("Got it!"),
            allow: s("Allow cookies"),
            deny: s("Decline"),
            link: s("Learn more"),
            policy: s("Cookie Policy"),
            manage: s("Manage preferences"),
            preferences_title: s("Cookie preferences"),
            save: s("Save preferences"),
            close: s("Close"),
            categories: [
                ("necessary", "Strictly necessary", "These cookies keep the site working (sign-in, security, your cookie choices) and can't be turned off."),
                ("analytics", "Analytics", "These cookies measure how visitors use the site so we can improve it."),
                ("marketing", "Marketing", "These cookies measure ads and build advertising audiences, sometimes shared with ad partners."),
                ("functionality", "Functionality", "These cookies enable extra features, such as the live chat."),
            ]
            .into_iter()
            .map(|(k, t, d)| (s(k), (s(t), s(d))))
            .collect(),
            columns: [s("Cookie"), s("Provider"), s("Purpose"), s("Lifetime")],
            session: s("Session"),
            this_site: s("This website"),
            change: s("Change cookie preferences"),
            purposes: map(&[
                ("session", "Keeps your session, such as staying signed in."),
                ("xsrf", "Protects forms against cross-site request forgery."),
                ("consent", "Remembers your cookie choices."),
                ("ledger", "Links your privacy choices to this browser."),
                ("visitors", "Tells visitors apart to measure how the site is used."),
                ("ads", "Measures ad conversions and builds advertising audiences."),
                ("recordings", "Records how visitors use pages (heatmaps and session replays)."),
                ("product", "Measures how each visitor uses the product."),
                ("chat", "Keeps your chat conversation."),
            ]),
        }
    }
}

impl Texts {
    fn category<'a>(&'a self, category: &'a str) -> (&'a str, &'a str) {
        self.categories
            .get(category)
            .map_or((category, ""), |(t, d)| (t.as_str(), d.as_str()))
    }

    fn purpose(&self, key: &str) -> String {
        self.purposes
            .get(key)
            .cloned()
            .unwrap_or_else(|| key.to_owned())
    }
}

/// A privacy ledger endpoint each choice is recorded to (laravel-lgpd-consent and friends).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Ledger {
    /// The `POST` URL, e.g. `/lgpd-consent`.
    pub url: String,
    /// localStorage key of the pending choice, e.g. `lgpd_consent_pending`.
    pub key: String,
    /// `consent` or `opt_out`.
    pub kind: String,
    /// Opt-out rights, e.g. `["sale_sharing"]`.
    pub rights: Vec<String>,
    /// The ledger's own cookie, listed in the policy (e.g. `lgpd_consent_id`).
    #[serde(skip)]
    pub cookie: String,
}

/// What the page renders with.
#[derive(Debug, Clone, Default)]
pub struct Page<'a> {
    /// Ids of the [`CATALOG`] scripts the app uses.
    pub installed: &'a [&'a str],
    pub ledgers: &'a [Ledger],
    /// Fallback CSRF token when there is no `XSRF-TOKEN` cookie.
    pub csrf_token: Option<&'a str>,
    pub texts: Texts,
}

fn e(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#039;")
}

/// A JSON value safe inside a `<script>` (`@js` with the HEX flags).
fn js(value: impl Serialize) -> String {
    serde_json::to_string(&value)
        .unwrap_or_default()
        .replace('<', "\\u003C")
        .replace('>', "\\u003E")
        .replace('&', "\\u0026")
        .replace('\'', "\\u0027")
}

fn nonce_attribute(nonce: Option<&str>) -> String {
    nonce
        .map(|nonce| format!(r#" nonce="{}""#, e(nonce)))
        .unwrap_or_default()
}

const STATE: &str = r"    window.cookieConsentState = window.cookieConsentState || (function (type, mode, gpc) {
        // Global Privacy Control: a request to opt out of the sale or sharing of personal information.
        gpc = gpc && typeof navigator !== 'undefined' && navigator.globalPrivacyControl === true;

        return function (status) {
            var state = {}, cookie;
            if (mode === 'categories') {
                if (status === undefined) {
                    cookie = document.cookie.match(/(?:^|;\s*)cc_cookie=([^;]*)/);
                    try { status = cookie ? JSON.parse(decodeURIComponent(cookie[1])).categories : undefined; } catch (e) { status = undefined; }
                }
                __CATEGORIES__.forEach(function (category) {
                    // No choice yet: opt-in waits for one, opt-out runs everything until the visitor refuses.
                    state[category] = status ? status.indexOf(category) !== -1 : type !== 'opt-in';
                });
            } else {
                if (status === undefined) {
                    status = (document.cookie.match(/(?:^|;\s*)cookieconsent_status=(\w+)/) || [])[1];
                }
                // opt-in: refused until 'allow'. opt-out/info: allowed unless 'deny'.
                var allowed = status === 'allow' || (type !== 'opt-in' && status !== 'deny');
                state = {analytics: allowed, marketing: allowed, functionality: allowed};
            }
            if (gpc) state.marketing = false;

            return state;
        };
    })(__ARGS__);
";

fn state(settings: &CookieConsentSettings) -> String {
    STATE.replace("__CATEGORIES__", &js(CATEGORIES)).replace(
        "__ARGS__",
        &format!(
            "{}, {}, {}",
            js(&settings.kind),
            js(&settings.mode),
            js(settings.honor_gpc)
        ),
    )
}

const CONSENT_MODE: &str = r"    window.cookieConsentMode = function (command, status) {
        // analytics_storage follows the analytics category, the ad signals the marketing one.
        var state = window.cookieConsentState(status);
        var ads = state.marketing ? 'granted' : 'denied', analytics = state.analytics ? 'granted' : 'denied';
        var consent = {ad_storage: ads, ad_user_data: ads, ad_personalization: ads, analytics_storage: analytics};
        if (command === 'default') consent.wait_for_update = 500;
        gtag('consent', command, consent);
    };
    window.cookieConsentMode('default');
";

/// The `<head>` part: the stylesheet, and the Consent Mode v2 defaults (before any Google tag).
#[must_use]
pub fn head(settings: &CookieConsentSettings, nonce: Option<&str>) -> String {
    let css = if settings.categories_mode() {
        &settings.preferences_css_url
    } else {
        &settings.css_url
    };
    let mut html = format!(
        r#"<link rel="stylesheet" type="text/css" href="{}"/>"#,
        e(css)
    );
    html.push('\n');
    if settings.consent_mode {
        html.push_str(&format!(
            "<script{}>\n    window.dataLayer = window.dataLayer || [];\n    function gtag(){{dataLayer.push(arguments);}}\n{}{}</script>\n",
            nonce_attribute(nonce),
            state(settings),
            CONSENT_MODE
        ));
    }
    html
}

const ACTIVATE: &str = r#"    // Scripts held with type='text/plain' data-category='…' run once their category is allowed.
    // A refusal after they ran takes effect on the next page load.
    window.cookieConsentActivate = function (state) {
        var queue = Array.prototype.filter.call(document.querySelectorAll('script[type="text/plain"][data-category]'), function (held) {
            if (held.cookieConsentQueued || !state[held.getAttribute('data-category')]) return false;
            held.cookieConsentQueued = true;

            return true;
        });

        (function next() {
            var held = queue.shift();
            if (!held) return;
            var script = document.createElement('script');
            Array.prototype.forEach.call(held.attributes, function (attribute) {
                if (attribute.name !== 'type' && attribute.name !== 'nonce') script.setAttribute(attribute.name, attribute.value);
            });
            // The nonce attribute reads empty once parsed; the property keeps it.
            if (held.nonce) script.nonce = held.nonce;
            script.text = held.text;
            // Inserted scripts load async: a blocking src one (no async/defer) must load before
            // the scripts after it run, as the page had it (e.g. a library, then its init).
            var blocking = held.hasAttribute('src') && !held.hasAttribute('async') && !held.hasAttribute('defer');
            if (blocking) {
                script.async = false;
                script.onload = script.onerror = next;
            }
            held.parentNode.replaceChild(script, held);
            if (!blocking) next();
        })();
    };
"#;

const LEDGERS: &str = r"    // Record each choice in the privacy ledgers. Per ledger: one pending slot (latest choice wins)
    // kept until the server confirms, one request at a time, so the latest choice is always
    // recorded last and survives failures and reloads. A choice is 'allow'/'deny' (banner mode)
    // or a JSON {category: bool} map.
    var privacyLedgers = __LEDGERS__.map(function (ledger) {
        var memory = null, busy = false;

        function pending() {
            try { return window.localStorage.getItem(ledger.key) || memory; } catch (e) { return memory; }
        }

        function store(status) {
            memory = status;
            try { status === null ? window.localStorage.removeItem(ledger.key) : window.localStorage.setItem(ledger.key, status); } catch (e) {}
        }

        function bodies(status) {
            var state = status === 'allow' || status === 'deny' ? null : JSON.parse(status);
            if (ledger.kind === 'opt_out') {
                // Refusing cookies (or the marketing category) opts out of the sale or sharing of personal
                // information (CCPA) / of the sale and targeted advertising (US state laws).
                var optedOut = state ? !state.marketing : status !== 'allow';

                return ledger.rights.map(function (right) { return {right: right, opted_out: optedOut}; });
            }
            if (!state) return [{purpose: 'cookies', granted: status === 'allow'}];

            return Object.keys(state).map(function (category) { return {purpose: 'cookies_' + category, granted: state[category]}; });
        }

        function post(body) {
            // XSRF-TOKEN cookie first: the embedded token goes stale on cached pages.
            var xsrf = document.cookie.match(/(?:^|;\s*)XSRF-TOKEN=([^;]*)/);
            var headers = {'Content-Type': 'application/json', 'Accept': 'application/json'};
            if (xsrf) {
                headers['X-XSRF-TOKEN'] = decodeURIComponent(xsrf[1]);
            } else if (__CSRF__) {
                headers['X-CSRF-TOKEN'] = __CSRF__;
            }

            return window.fetch(ledger.url, {
                method: 'POST',
                credentials: 'same-origin',
                keepalive: true,
                headers: headers,
                body: JSON.stringify(body)
            }).then(function (response) {
                // Other 4xx (e.g. 422 unknown purpose) will never succeed: drop them. 419/429 may.
                return response.ok || (response.status >= 400 && response.status < 500 && response.status !== 419 && response.status !== 429);
            }, function () {
                return false;
            });
        }

        function send(status, attempt) {
            if (busy) return;
            busy = true;
            bodies(status).reduce(function (previous, body) {
                return previous.then(function (done) { return done ? post(body) : false; });
            }, Promise.resolve(true)).then(function (done) {
                busy = false;
                var latest = pending();
                if (latest !== status) {
                    if (latest) send(latest, 0);
                } else if (done) {
                    store(null);
                } else if (attempt < 2) {
                    // A newer choice may replace this one before the timer fires: then it is obsolete.
                    setTimeout(function () { if (pending() === status) send(status, attempt + 1); }, 2000 * (attempt + 1));
                }
                // Still failing: stays pending and is retried on the next page load.
            });
        }

        return {
            choose: function (status) { store(status); send(status, 0); },
            resume: function () { var status = pending(); if (status) send(status, 0); }
        };
    });
    privacyLedgers.forEach(function (ledger) { ledger.resume(); });
";

/// The end-of-`<body>` part: the banner library and its configuration.
#[must_use]
pub fn body(settings: &CookieConsentSettings, page: &Page<'_>, nonce: Option<&str>) -> String {
    let categories_mode = settings.categories_mode();
    let ledgers = !page.ledgers.is_empty();
    let texts = &page.texts;
    let content = |value: &Option<String>, fallback: &str| {
        value.clone().unwrap_or_else(|| fallback.to_owned())
    };
    let header = content(&settings.content_header, &texts.header);
    let message = content(&settings.content_message, &texts.message);
    let allow = content(&settings.content_allow, &texts.allow);
    let deny = content(&settings.content_deny, &texts.deny);
    let link = content(&settings.content_link, &texts.link);

    let nonce = nonce_attribute(nonce);
    let src = if categories_mode {
        &settings.preferences_js_url
    } else {
        &settings.js_url
    };
    let mut out = format!(
        "<script{nonce} src=\"{}\"\n        data-cfasync=\"false\"></script>\n<script{nonce}>\n",
        e(src)
    );
    if settings.block_scripts || categories_mode || ledgers {
        out.push_str(&state(settings));
    }
    if settings.block_scripts {
        out.push_str(ACTIVATE);
    }
    if ledgers {
        out.push_str(
            &LEDGERS
                .replace("__LEDGERS__", &js(page.ledgers))
                .replace("__CSRF__", &js(page.csrf_token)),
        );
    }

    if categories_mode {
        let categories = settings.categories_in_use(page.installed);
        let position = match settings.position.as_str() {
            "top" => "top center".to_owned(),
            "bottom" => "bottom center".to_owned(),
            other => other.replace('-', " "),
        };
        let mut description = e(&message);
        if let Some(href) = &settings.content_href {
            description.push_str(&format!(
                r#" <a href="{}" target="{}" rel="noopener noreferrer nofollow">{}</a>"#,
                e(href),
                e(&settings.content_target),
                e(&link)
            ));
        }
        let sections: Vec<Value> = std::iter::once("necessary")
            .chain(categories.iter().copied())
            .map(|category| {
                let (title, description) = texts.category(category);
                json!({"title": title, "description": description, "linkedCategory": category})
            })
            .collect();
        let config = json!({
            "mode": if settings.kind == "opt-in" { "opt-in" } else { "opt-out" },
            "manageScriptTags": false,
            "guiOptions": {
                "consentModal": {"layout": "box", "position": position},
                "preferencesModal": {"layout": "box"},
            },
            "language": {
                "default": "app",
                "translations": {"app": {
                    "consentModal": {
                        "title": header,
                        "description": description,
                        "acceptAllBtn": allow,
                        "acceptNecessaryBtn": deny,
                        "showPreferencesBtn": texts.manage,
                    },
                    "preferencesModal": {
                        "title": texts.preferences_title,
                        "acceptAllBtn": allow,
                        "acceptNecessaryBtn": deny,
                        "savePreferencesBtn": texts.save,
                        "closeIconLabel": texts.close,
                        "sections": sections,
                    },
                }},
            },
        });
        out.push_str("    (function () {\n");
        out.push_str(&format!(
            "        var categories = {};\n\n",
            js(&categories)
        ));
        out.push_str("        function apply(accepted, record) {\n            var state = window.cookieConsentState(accepted);\n");
        if settings.block_scripts {
            out.push_str("            window.cookieConsentActivate(state);\n");
        }
        if settings.consent_mode {
            out.push_str("            window.cookieConsentMode('update', accepted);\n");
        }
        if ledgers {
            out.push_str("            if (record) {\n                var choice = {};\n                categories.forEach(function (category) { choice[category] = state[category]; });\n                privacyLedgers.forEach(function (ledger) { ledger.choose(JSON.stringify(choice)); });\n            }\n");
        }
        out.push_str("        }\n\n");
        out.push_str(&format!(
            "        var optIn = {} === 'opt-in', initial = window.cookieConsentState(optIn ? [] : undefined);\n",
            js(&settings.kind)
        ));
        out.push_str(&format!("        var config = {};\n", js(&config)));
        out.push_str(concat!(
            "        config.categories = {necessary: {enabled: true, readOnly: true}};\n",
            "        categories.forEach(function (category) { config.categories[category] = {enabled: initial[category]}; });\n",
            "        // Every page load with a saved choice, and the first choice.\n",
            "        config.onConsent = function (event) { apply(event.cookie.categories, false); };\n",
            "        config.onFirstConsent = function (event) { apply(event.cookie.categories, true); };\n",
            "        config.onChange = function (event) { apply(event.cookie.categories, true); };\n\n",
            "        window.CookieConsent.run(config);\n",
        ));
        if settings.block_scripts {
            out.push_str("        // No choice yet: opt-out runs the allowed categories right away.\n        if (!window.CookieConsent.validConsent()) window.cookieConsentActivate(initial);\n");
        }
        out.push_str("    })();\n");
    } else {
        let config = json!({
            "type": settings.kind,
            "palette": {
                "popup": {"background": settings.popup_background, "link": settings.popup_link, "text": settings.popup_text},
                "button": {"background": settings.button_background, "border": settings.button_border, "text": settings.button_text},
                "highlight": {"background": settings.highlight_background, "border": settings.highlight_border, "text": settings.highlight_text},
            },
            "position": settings.position,
            "theme": settings.theme,
            "showLink": settings.content_href.is_some(),
            // cookieconsent's defaults minus their English aria-labels, so the translated visible text is the accessible name.
            "elements": {
                "messagelink": r#"<span id="cookieconsent:desc" class="cc-message">{{message}} <a role=button tabindex="0" class="cc-link" href="{{href}}" rel="noopener noreferrer nofollow" target="{{target}}">{{link}}</a></span>"#,
                "dismiss": r#"<a role=button tabindex="0" class="cc-btn cc-dismiss">{{dismiss}}</a>"#,
                "allow": r#"<a role=button tabindex="0" class="cc-btn cc-allow">{{allow}}</a>"#,
                "deny": r#"<a role=button tabindex="0" class="cc-btn cc-deny">{{deny}}</a>"#,
                "link": r#"<a role=button tabindex="0" class="cc-link" href="{{href}}" rel="noopener noreferrer nofollow" target="{{target}}">{{link}}</a>"#,
            },
            "content": {
                "header": header,
                "message": message,
                "dismiss": content(&settings.content_dismiss, &texts.dismiss),
                "allow": allow,
                "deny": deny,
                "link": link,
                "href": settings.content_href,
                "close": settings.content_close,
                "target": settings.content_target,
                "policy": content(&settings.content_policy, &texts.policy),
            },
        });
        out.push_str(&format!("    var cookieConsentConfig = {};\n", js(&config)));
        if settings.block_scripts {
            out.push_str("    window.cookieConsentActivate(window.cookieConsentState());\n");
        }
        if settings.consent_mode || settings.block_scripts || ledgers {
            out.push_str("    cookieConsentConfig.onStatusChange = function (status) {\n");
            if settings.consent_mode {
                out.push_str("        window.cookieConsentMode('update', status);\n");
            }
            if settings.block_scripts {
                out.push_str(
                    "        window.cookieConsentActivate(window.cookieConsentState(status));\n",
                );
            }
            if ledgers {
                out.push_str("        // 'dismiss' is not a choice.\n        if (status === 'allow' || status === 'deny') {\n            privacyLedgers.forEach(function (ledger) { ledger.choose(status); });\n        }\n");
            }
            out.push_str("    };\n");
        }
        out.push_str("    window.cookieconsent.initialise(cookieConsentConfig);\n");
    }
    out.push_str("</script>\n");
    out
}

/// A row of the cookie policy table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CookieRow {
    pub name: String,
    pub provider: String,
    pub purpose: String,
    /// `"1 year"`, `"30 minutes"` or `"session"`.
    pub lifetime: String,
    /// `necessary`, `analytics`, `marketing` or `functionality`.
    pub category: String,
}

/// The app's own cookies for the policy table.
#[derive(Debug, Clone)]
pub struct Policy {
    /// Session cookie name.
    pub session_cookie: String,
    /// Session lifetime, e.g. `"120 minutes"` or `"session"`.
    pub session_lifetime: String,
    /// Extra rows of your own.
    pub cookies: Vec<CookieRow>,
}

impl Default for Policy {
    fn default() -> Self {
        Self {
            session_cookie: "laravel_session".into(),
            session_lifetime: "120 minutes".into(),
            cookies: Vec::new(),
        }
    }
}

/// `"13 months"` -> `"1 year 1 month"`, `"120 minutes"` -> `"2 hours"` (two largest parts).
#[must_use]
pub fn humanize(value: &str, session: &str) -> String {
    if value == "session" {
        return session.to_owned();
    }
    let mut words = value.split_whitespace();
    let (Some(Ok(count)), Some(unit)) = (words.next().map(str::parse::<u64>), words.next()) else {
        return value.to_owned();
    };
    let unit = unit.trim_end_matches('s');
    let parts: Vec<(u64, &str)> = match unit {
        "year" | "month" => {
            let months = if unit == "year" { count * 12 } else { count };
            vec![(months / 12, "year"), (months % 12, "month")]
        }
        "week" | "day" | "hour" | "minute" | "second" => {
            let factor = match unit {
                "week" => 604_800,
                "day" => 86_400,
                "hour" => 3_600,
                "minute" => 60,
                _ => 1,
            };
            let mut seconds = count * factor;
            [
                ("day", 86_400),
                ("hour", 3_600),
                ("minute", 60),
                ("second", 1),
            ]
            .into_iter()
            .map(|(name, size)| {
                let n = seconds / size;
                seconds %= size;
                (n, name)
            })
            .collect()
        }
        _ => return value.to_owned(),
    };
    parts
        .into_iter()
        .filter(|(n, _)| *n > 0)
        .take(2)
        .map(|(n, name)| format!("{n} {name}{}", if n == 1 { "" } else { "s" }))
        .collect::<Vec<_>>()
        .join(" ")
}

/// The cookie table of your cookie policy: the app's cookies, the ledgers' and those of the
/// installed scripts, grouped by category.
#[must_use]
pub fn policy(settings: &CookieConsentSettings, page: &Page<'_>, policy: &Policy) -> String {
    let texts = &page.texts;
    let site = &texts.this_site;
    let row =
        |name: &str, provider: &str, purpose: String, lifetime: &str, category: &str| CookieRow {
            name: name.into(),
            provider: provider.into(),
            purpose,
            lifetime: lifetime.into(),
            category: category.into(),
        };
    let mut rows = vec![
        row(
            &policy.session_cookie,
            site,
            texts.purpose("session"),
            &policy.session_lifetime,
            "necessary",
        ),
        row(
            "XSRF-TOKEN",
            site,
            texts.purpose("xsrf"),
            &policy.session_lifetime,
            "necessary",
        ),
        if settings.categories_mode() {
            row(
                "cc_cookie",
                site,
                texts.purpose("consent"),
                "6 months",
                "necessary",
            )
        } else {
            row(
                "cookieconsent_status",
                site,
                texts.purpose("consent"),
                "1 year",
                "necessary",
            )
        },
    ];
    for ledger in page.ledgers.iter().filter(|l| !l.cookie.is_empty()) {
        rows.push(row(
            &ledger.cookie,
            site,
            texts.purpose("ledger"),
            "13 months",
            "necessary",
        ));
    }
    for script in CATALOG.iter().filter(|s| page.installed.contains(&s.id)) {
        let category = settings.assigned(script.id).unwrap_or("necessary");
        for (name, lifetime, purpose) in script.cookies {
            rows.push(row(
                name,
                script.provider,
                texts.purpose(purpose),
                lifetime,
                category,
            ));
        }
    }
    rows.extend(policy.cookies.iter().cloned());

    let mut html = String::from("<div class=\"cookie-policy\">\n");
    for category in std::iter::once("necessary").chain(CATEGORIES) {
        let group: Vec<&CookieRow> = rows.iter().filter(|r| r.category == category).collect();
        if group.is_empty() {
            continue;
        }
        let (title, description) = texts.category(category);
        html.push_str(&format!(
            "    <section class=\"cookie-policy-category\">\n        <h3>{}</h3>\n        <p>{}</p>\n        <table>\n            <thead>\n            <tr>\n",
            e(title),
            e(description)
        ));
        for column in &texts.columns {
            html.push_str(&format!(
                "                <th scope=\"col\">{}</th>\n",
                e(column)
            ));
        }
        html.push_str("            </tr>\n            </thead>\n            <tbody>\n");
        for r in group {
            html.push_str(&format!(
                "            <tr>\n                <td><code>{}</code></td>\n                <td>{}</td>\n                <td>{}</td>\n                <td>{}</td>\n            </tr>\n",
                e(&r.name),
                e(&r.provider),
                e(&r.purpose),
                e(&humanize(&r.lifetime, &texts.session))
            ));
        }
        html.push_str("            </tbody>\n        </table>\n    </section>\n");
    }
    if settings.categories_mode() {
        html.push_str(&format!(
            "    <p><button type=\"button\" data-cc=\"show-preferencesModal\">{}</button></p>\n",
            e(&texts.change)
        ));
    }
    html.push_str("</div>\n");
    html
}

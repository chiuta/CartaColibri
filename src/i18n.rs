//! The 19 interface languages added to the first 8 (Romania's other national-minority languages,
//! Esperanto and Latin). Each is one JSON file in `i18n/` ({id: text}; ids `u:<key>` for the web page,
//! `x:<key>` for the program itself) built into the program and served at `GET /i18n/<code>.json`.

use std::collections::HashMap;
use std::sync::OnceLock;

/// (code, English name, own name)
pub const LANGS: [(&str, &str, &str); 19] = [
    ("uk", "Ukrainian", "Українська"),
    ("tr", "Turkish", "Türkçe"),
    ("crh", "Crimean Tatar", "Qırımtatarca"),
    ("ru", "Russian", "Русский"),
    ("sr", "Serbian", "Српски"),
    ("sk", "Slovak", "Slovenčina"),
    ("bg", "Bulgarian", "Български"),
    ("hr", "Croatian", "Hrvatski"),
    ("el", "Greek", "Ελληνικά"),
    ("yi", "Yiddish", "ייִדיש"),
    ("cs", "Czech", "Čeština"),
    ("pl", "Polish", "Polski"),
    ("hy", "Armenian", "Հայերեն"),
    ("rue", "Rusyn", "Русиньскый"),
    ("sq", "Albanian", "Shqip"),
    ("mk", "Macedonian", "Македонски"),
    ("rmy", "Romani", "Romani (Vlax)"),
    ("eo", "Esperanto", "Esperanto"),
    ("la", "Latin", "Latina"),
];

static FILES: [(&str, &str); 19] = [
    ("uk", include_str!("../i18n/uk.json")),
    ("tr", include_str!("../i18n/tr.json")),
    ("crh", include_str!("../i18n/crh.json")),
    ("ru", include_str!("../i18n/ru.json")),
    ("sr", include_str!("../i18n/sr.json")),
    ("sk", include_str!("../i18n/sk.json")),
    ("bg", include_str!("../i18n/bg.json")),
    ("hr", include_str!("../i18n/hr.json")),
    ("el", include_str!("../i18n/el.json")),
    ("yi", include_str!("../i18n/yi.json")),
    ("cs", include_str!("../i18n/cs.json")),
    ("pl", include_str!("../i18n/pl.json")),
    ("hy", include_str!("../i18n/hy.json")),
    ("rue", include_str!("../i18n/rue.json")),
    ("sq", include_str!("../i18n/sq.json")),
    ("mk", include_str!("../i18n/mk.json")),
    ("rmy", include_str!("../i18n/rmy.json")),
    ("eo", include_str!("../i18n/eo.json")),
    ("la", include_str!("../i18n/la.json")),
];

fn parsed() -> &'static HashMap<&'static str, HashMap<String, String>> {
    static P: OnceLock<HashMap<&'static str, HashMap<String, String>>> = OnceLock::new();
    P.get_or_init(|| {
        FILES
            .iter()
            .map(|(c, j)| (*c, serde_json::from_str(j).unwrap_or_default()))
            .collect()
    })
}

/// The web-page texts of one added language as JSON (`{key: text}`, keys without the `u:` prefix), or
/// `None` for a language that is not one of the 19.
pub fn interface_json(code: &str) -> Option<String> {
    let m = parsed().get(code)?;
    let o: serde_json::Map<String, serde_json::Value> = m
        .iter()
        .filter_map(|(k, v)| {
            k.strip_prefix("u:")
                .map(|k| (format!("u:{k}"), serde_json::Value::String(v.clone())))
        })
        .collect();
    serde_json::to_string(&o).ok()
}

/// The code of an added language given as a code, its English or its own name.
pub fn code_of(l: &str) -> Option<&'static str> {
    let l = l.trim().to_lowercase();
    LANGS
        .iter()
        .find(|(c, e, n)| *c == l || e.to_lowercase() == l || n.to_lowercase() == l)
        .map(|(c, _, _)| *c)
}

/// English name of an added language code.
pub fn english_name(code: &str) -> Option<&'static str> {
    LANGS
        .iter()
        .find(|(c, _, _)| *c == code)
        .map(|(_, e, _)| *e)
}

/// A friendly command-line text (`x:cli_<key>`) in an added language.
pub fn cli(code: &str, key: &str) -> Option<&'static str> {
    static C: OnceLock<HashMap<(&'static str, String), &'static str>> = OnceLock::new();
    C.get_or_init(|| {
        let mut out = HashMap::new();
        for (c, m) in parsed() {
            for (k, v) in m {
                if let Some(k) = k.strip_prefix("x:cli_")
                    && !v.trim().is_empty()
                {
                    out.insert((*c, k.to_string()), &*Box::leak(v.clone().into_boxed_str()));
                }
            }
        }
        out
    })
    .get(&(code, key.to_string()))
    .copied()
}

/// "not found in your documents" in an added language.
pub fn not_found(code: &str) -> Option<&'static str> {
    static N: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    N.get_or_init(|| {
        parsed()
            .iter()
            .filter_map(|(c, m)| {
                m.get("x:not_found")
                    .filter(|s| !s.trim().is_empty())
                    .map(|s| (*c, &*Box::leak(s.clone().into_boxed_str())))
            })
            .collect()
    })
    .get(code)
    .copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_added_language_is_built_in_and_has_its_interface_texts() {
        for (c, _, _) in LANGS {
            let j = interface_json(c).unwrap_or_else(|| panic!("{c} missing"));
            let v: serde_json::Value = serde_json::from_str(&j).unwrap();
            assert!(v.as_object().unwrap().len() > 400, "{c} has too few texts");
            assert!(not_found(c).is_some(), "{c} has no not-found sentence");
        }
        assert!(interface_json("en").is_none() && interface_json("../x").is_none());
    }

    #[test]
    fn languages_are_found_by_code_or_name() {
        assert_eq!(code_of("UK"), Some("uk"));
        assert_eq!(code_of("Ukrainian"), Some("uk"));
        assert_eq!(code_of("Українська"), Some("uk"));
        assert_eq!(code_of("French"), None);
        assert_eq!(english_name("yi"), Some("Yiddish"));
    }
}

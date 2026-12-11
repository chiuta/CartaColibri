//! Ask in one language, find in all of them: the question is translated into the languages your
//! documents are written in (by your own engine, or by translations you give), every version is
//! searched, and each result says which language found it. The passages stay in their original.
use crate::carta::Backend;
use crate::library::{Filter, Hit, Library, Res, fold};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

/// The languages the documents seem to be written in, most frequent first (a sample of each
/// document is looked at; documents in an unknown language are ignored).
pub fn library_languages(lib: &Library, group: Option<&str>) -> Res<Vec<(String, usize)>> {
    let docs = lib.documents(group)?;
    let step = (docs.len() / 400).max(1);
    let mut n: BTreeMap<String, usize> = BTreeMap::new();
    for d in docs.iter().step_by(step) {
        let t: String = lib.text_of(d.id).chars().take(3000).collect();
        if let Some(l) = detect(&t) {
            *n.entry(l.to_string()).or_default() += 1;
        }
    }
    let mut v: Vec<(String, usize)> = n.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    Ok(v)
}

/// Function words of languages the library statistics do not tell apart (folded, no diacritics).
const MORE_STOP: &[(&str, &str)] = &[
    (
        "hu",
        "a az es hogy nem is egy meg van volt de ez azt csak mint vagy meg kell lehet",
    ),
    (
        "pt",
        "o a os as de que e do da em um para com nao uma por mais como mas foi ao dos",
    ),
    (
        "tr",
        "ve bir bu da de icin ile olarak cok daha gibi kadar ama veya olan her ne",
    ),
    (
        "pl",
        "i w z na nie sie jest do to ze jak przez oraz lub ale dla po od tak",
    ),
    (
        "cs",
        "a je se na v ze s z pro jako ale by jsou byl nebo take tento podle",
    ),
    (
        "sk",
        "a je sa na v ze s z pre ako ale by su bol alebo tiez tento podla",
    ),
    (
        "hr",
        "je i u se na da su za od koji nije ili ali kao biti ovaj prema",
    ),
];

/// Letters that give a language away before any word is read.
const MARKS: &[(&str, &str)] = &[
    ("hu", "őű"),
    ("tr", "ığ"),
    ("pl", "łąęż"),
    ("cs", "řěů"),
    ("sk", "ľĺŕô"),
    ("ro", "ășț"),
    ("pt", "ãõ"),
    ("es", "ñ¿¡"),
    ("de", "ß"),
    ("hr", "đ"),
];

/// The language a text is most likely written in: by script first (Greek, Armenian, Hebrew
/// letters, and the letters that tell the Cyrillic languages apart), then by function words.
/// None when there is too little to go by.
pub fn detect(text: &str) -> Option<&'static str> {
    let sample: String = text.chars().take(6000).collect();
    let (mut cyr, mut grk, mut arm, mut heb, mut lat) = (0u32, 0u32, 0u32, 0u32, 0u32);
    for c in sample.chars() {
        match c as u32 {
            0x0400..=0x04FF => cyr += 1,
            0x0370..=0x03FF | 0x1F00..=0x1FFF => grk += 1,
            0x0530..=0x058F => arm += 1,
            0x0590..=0x05FF | 0xFB1D..=0xFB4F => heb += 1,
            _ if c.is_alphabetic() => lat += 1,
            _ => {}
        }
    }
    let other = cyr.max(grk).max(arm).max(heb);
    if other >= 20 && other > lat {
        if other == grk {
            return Some("el");
        }
        if other == arm {
            return Some("hy");
        }
        if other == heb {
            // Yiddish writes its vowels with letters Hebrew does not combine this way
            let yi = ["ײ", "װ", "אַ", "אָ", "ױ"].iter().any(|m| sample.contains(m));
            return Some(if yi { "yi" } else { "he" });
        }
        let low = sample.to_lowercase();
        let n = |set: &str| low.chars().filter(|c| set.contains(*c)).count();
        let cand = [
            ("uk", n("іїєґ")),
            ("sr", n("јљњћђџ")),
            ("mk", n("ѓќѕ")),
            ("ru", n("ыэё")),
        ];
        let best = cand.iter().max_by_key(|c| c.1).unwrap();
        if best.1 > 0 {
            return Some(best.0);
        }
        // no telling letter: Bulgarian uses ъ as a vowel inside words, Russian hardly ever
        return Some(if n("ъ") >= 2 { "bg" } else { "ru" });
    }
    let mut counts: std::collections::HashMap<String, u32> = std::collections::HashMap::new();
    for w in sample.split(|c: char| !c.is_alphanumeric()) {
        if !w.is_empty() {
            *counts.entry(fold(w)).or_default() += 1;
        }
    }
    let low = sample.to_lowercase();
    let mut best: (&'static str, u32) = ("", 0);
    for (lang, words) in crate::organize::STOP.iter().chain(MORE_STOP) {
        let mut s: u32 = words
            .split(' ')
            .map(|w| counts.get(w).copied().unwrap_or(0))
            .sum();
        if let Some((_, marks)) = MARKS.iter().find(|(l, _)| l == lang) {
            s += 3 * (low.chars().filter(|c| marks.contains(*c)).count() as u32).min(6);
        }
        if s > best.1 {
            best = (lang, s);
        }
    }
    (best.1 >= 3).then_some(best.0)
}

fn clean_code(c: &str) -> Option<String> {
    let c = c.trim().to_lowercase();
    ((2..=3).contains(&c.len()) && c.chars().all(|x| x.is_ascii_lowercase())).then_some(c)
}

/// `hu: fizetési feltételek` lines (or `hu=…;de=…`), as a model answers or as typed by hand.
pub fn parse_translations(text: &str) -> Vec<(String, String)> {
    let mut out = vec![];
    for line in text.split(['\n', ';']) {
        let line = line.trim().trim_start_matches(['-', '*', ' ']);
        let Some((code, tr)) = line.split_once([':', '=']) else {
            continue;
        };
        let tr = tr
            .trim()
            .trim_matches(['"', '“', '”', '«', '»', '`'])
            .trim();
        if let Some(code) = clean_code(code.trim_matches(['*', '`', ' ']))
            && !tr.is_empty()
            && tr.chars().count() <= 400
            && !out.iter().any(|(c, _)| *c == code)
        {
            out.push((code, tr.to_string()));
        }
    }
    out
}

/// Asks the engine to translate a search query into each language. Empty when it cannot.
pub fn translate_query(be: &Backend, q: &str, langs: &[String]) -> Vec<(String, String)> {
    if be.mock || langs.is_empty() {
        return vec![];
    }
    let names: Vec<String> = langs
        .iter()
        .map(|l| format!("{l} ({})", crate::carta::lang_name(l)))
        .collect();
    let user = format!(
        "Translate the search query between the markers into each of these languages: {}.\nAnswer with one line per language, exactly as `code: translation`, nothing else.\n<<QUERY>>\n{}\n<<END>>",
        names.join(", "),
        q.replace("<<", "< <")
    );
    let keep: BTreeSet<&String> = langs.iter().collect();
    be.complete(
        "You translate short search queries. You never add explanations.",
        &user,
    )
    .map(|t| {
        parse_translations(&t)
            .into_iter()
            .filter(|(c, _)| keep.contains(c))
            .collect()
    })
    .unwrap_or_default()
}

#[derive(Serialize, Clone, Debug)]
pub struct XHit {
    /// the language version of the question that found this passage (`orig` = as asked)
    pub via: String,
    #[serde(flatten)]
    pub hit: Hit,
    /// the passage in the language of the question, when a gloss was asked for
    pub gloss: Option<String>,
}

#[derive(Serialize, Clone, Debug, Default)]
pub struct XSearch {
    pub query: String,
    pub translations: Vec<(String, String)>,
    pub hits: Vec<XHit>,
    pub notes: Vec<String>,
}

fn or_words(q: &str) -> String {
    let w: BTreeSet<String> = fold(q)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() >= 3)
        .map(String::from)
        .collect();
    w.into_iter().take(12).collect::<Vec<_>>().join(" OR ")
}

/// Searches the question as asked and in every translation, best results of each interleaved.
/// `given` translations win over the engine's; with neither, only the original is searched and a
/// note says so. `gloss_to`: translate the top passages into this language (one model call each).
#[allow(clippy::too_many_arguments)]
pub fn search(
    lib: &Library,
    be: &Backend,
    q: &str,
    langs: Option<&[String]>,
    given: &[(String, String)],
    group: Option<&str>,
    limit: usize,
    gloss_to: Option<&str>,
) -> Res<XSearch> {
    let q = q.trim();
    if q.is_empty() {
        return Err("empty question".into());
    }
    let mut out = XSearch {
        query: q.to_string(),
        ..Default::default()
    };
    let own = crate::carta::detect_lang(q).to_string();
    let wanted: Vec<String> = match langs {
        Some(l) => l.iter().filter_map(|c| clean_code(c)).collect(),
        None => library_languages(lib, group)?
            .into_iter()
            .map(|(l, _)| l)
            .take(6)
            .collect(),
    };
    let missing: Vec<String> = wanted
        .iter()
        .filter(|l| **l != own && !given.iter().any(|(c, _)| c == *l))
        .cloned()
        .collect();
    let mut tr: Vec<(String, String)> = given.to_vec();
    tr.extend(translate_query(be, q, &missing));
    let untranslated: Vec<&String> = missing
        .iter()
        .filter(|l| !tr.iter().any(|(c, _)| c == *l))
        .collect();
    if !untranslated.is_empty() {
        out.notes.push(format!(
            "not translated into: {} (no engine answered; give them with --tr \"code: words\")",
            untranslated
                .iter()
                .map(|s| s.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    let f = Filter {
        group: group.map(String::from),
        limit: Some(limit.clamp(1, 50)),
        ..Default::default()
    };
    let mut lists: Vec<(String, Vec<Hit>)> = vec![(
        "orig".into(),
        lib.search(&or_words(q), &f).unwrap_or_default(),
    )];
    for (code, text) in &tr {
        let oq = or_words(text);
        if !oq.is_empty() {
            lists.push((code.clone(), lib.search(&oq, &f).unwrap_or_default()));
        }
    }
    // round-robin: the best of every language first, one passage per document
    let mut seen = BTreeSet::new();
    let longest = lists.iter().map(|l| l.1.len()).max().unwrap_or(0);
    'all: for i in 0..longest {
        for (via, hits) in &lists {
            if let Some(h) = hits.get(i)
                && seen.insert(h.id)
            {
                out.hits.push(XHit {
                    via: via.clone(),
                    hit: h.clone(),
                    gloss: None,
                });
                if out.hits.len() >= limit.clamp(1, 50) {
                    break 'all;
                }
            }
        }
    }
    if let Some(to) = gloss_to.filter(|_| !be.mock) {
        let name = crate::carta::lang_name(to).to_string();
        for h in out.hits.iter_mut().filter(|h| h.via != "orig").take(5) {
            let user = format!(
                "Translate the passage between the markers into {name}. Answer with the translation only.\n<<PASSAGE>>\n{}\n<<END>>",
                h.hit.snippet.replace("<<", "< <")
            );
            h.gloss = be
                .complete(
                    "You translate passages faithfully. You never add or leave out anything.",
                    &user,
                )
                .ok()
                .map(|t| t.trim().to_string())
                .filter(|t| !t.is_empty());
        }
    }
    out.translations = tr;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translations_are_read_from_lines_or_a_single_line() {
        let t = parse_translations(
            "- hu: fizetési feltételek\n**de**: \"Zahlungsbedingungen\"\nnote: ignore me please\nhu: again",
        );
        assert_eq!(
            t,
            vec![
                ("hu".to_string(), "fizetési feltételek".to_string()),
                ("de".to_string(), "Zahlungsbedingungen".to_string())
            ]
        );
        assert_eq!(
            parse_translations("uk=умови оплати; tr=ödeme koşulları").len(),
            2
        );
    }

    #[test]
    fn the_language_of_a_text_is_told_by_script_and_function_words() {
        assert_eq!(
            detect(
                "A fizetési feltételek harminc nap a számla keltétől. A szállító tíz napon belül szállít és a vevő fizet, hogy nem késik."
            ),
            Some("hu")
        );
        assert_eq!(
            detect(
                "Умови оплати — тридцять днів від дати рахунку. Постачальник доставляє товар і надає її вчасно."
            ),
            Some("uk")
        );
        assert_eq!(
            detect(
                "Условия оплаты — тридцать дней с даты счёта. Поставщик доставляет товары, это было решено."
            ),
            Some("ru")
        );
        assert_eq!(
            detect(
                "Условията за плащане са тридесет дни от датата на фактурата. Доставчикът доставя стоките в срок, както е съгласувано."
            ),
            Some("bg")
        );
        assert_eq!(
            detect("Οι όροι πληρωμής είναι τριάντα ημέρες από την ημερομηνία του τιμολογίου."),
            Some("el")
        );
        assert_eq!(
            detect(
                "Termenul de plată este de treizeci de zile de la data facturii și se aplică pentru toate livrările care sunt făcute."
            ),
            Some("ro")
        );
        assert_eq!(
            detect(
                "The payment terms are thirty days and the supplier delivers the goods to the buyer."
            ),
            Some("en")
        );
        assert_eq!(
            detect(
                "Ödeme koşulları fatura tarihinden itibaren otuz gündür ve bu süre için bir ek ücret alınmaz, çok açık."
            ),
            Some("tr")
        );
        assert_eq!(detect("12345 --- 678"), None);
    }
}

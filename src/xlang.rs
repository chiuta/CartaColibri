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
        let l = crate::organize::guess_language(&t);
        if l != "?" && !l.is_empty() {
            *n.entry(l.to_string()).or_default() += 1;
        }
    }
    let mut v: Vec<(String, usize)> = n.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    Ok(v)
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
        let tr = tr.trim().trim_matches(['"', '“', '”', '«', '»', '`']).trim();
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
    be.complete("You translate short search queries. You never add explanations.", &user)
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
            untranslated.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", ")
        ));
    }
    let f = Filter {
        group: group.map(String::from),
        limit: Some(limit.clamp(1, 50)),
        ..Default::default()
    };
    let mut lists: Vec<(String, Vec<Hit>)> = vec![("orig".into(), lib.search(&or_words(q), &f).unwrap_or_default())];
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
                .complete("You translate passages faithfully. You never add or leave out anything.", &user)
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
        let t = parse_translations("- hu: fizetési feltételek\n**de**: \"Zahlungsbedingungen\"\nnote: ignore me please\nhu: again");
        assert_eq!(
            t,
            vec![
                ("hu".to_string(), "fizetési feltételek".to_string()),
                ("de".to_string(), "Zahlungsbedingungen".to_string())
            ]
        );
        assert_eq!(parse_translations("uk=умови оплати; tr=ödeme koşulları").len(), 2);
    }
}

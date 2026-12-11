//! The devil's advocate: for a statement of yours, two files of evidence from the library — what
//! supports it and what speaks against it — and which side has more, newer and more independent
//! sources. No model is used: a sentence "speaks against" when it is about the same thing but
//! differs in a number or in a negation. Treat it as a list of places to read, not as a verdict.
use crate::library::{Filter, Library, Res, fold};
use regex::Regex;
use serde::Serialize;
use std::collections::BTreeSet;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Evidence {
    pub path: String,
    pub sentence: String,
    /// share (0..1) of the statement's words found in the sentence
    pub overlap: f64,
    /// last change of the document, Unix seconds
    pub mtime: i64,
    /// why it is on this side: `agrees`, `number differs`, `negation differs`
    pub why: &'static str,
}

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Side {
    pub evidence: Vec<Evidence>,
    pub documents: usize,
    /// documents that are not copies of each other
    pub independent: usize,
    pub newest: i64,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Case {
    pub claim: String,
    pub pro: Side,
    pub contra: Side,
    /// `supported` | `contested` | `contradicted` | `no evidence`
    pub verdict: &'static str,
}

const NEG: &[&str] = &[
    "not",
    "no",
    "never",
    "without",
    "neither",
    "nor",
    "cannot",
    "nu",
    "niciodata",
    "fara",
    "nici",
    "pas",
    "jamais",
    "sans",
    "aucun",
    "nicht",
    "kein",
    "keine",
    "nie",
    "ohne",
    "non",
    "mai",
    "senza",
    "nunca",
    "sin",
    "nem",
    "soha",
    "nelkul",
    "nao",
];

fn words(s: &str) -> BTreeSet<String> {
    fold(s)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() >= 4 && !w.chars().all(|c| c.is_ascii_digit()))
        .map(String::from)
        .collect()
}

fn numbers(s: &str) -> BTreeSet<String> {
    let re = Regex::new(r"\d+(?:[.,]\d+)*").unwrap();
    let mut n: BTreeSet<String> = re.find_iter(s).map(|m| m.as_str().to_string()).collect();
    // spelled-out small numbers count as their digits, so "thirty days" equals "30 days" and
    // differs from "sixty days"
    const SPELLED: &[(&str, &str)] = &[
        ("one", "1"),
        ("two", "2"),
        ("three", "3"),
        ("four", "4"),
        ("five", "5"),
        ("six", "6"),
        ("seven", "7"),
        ("eight", "8"),
        ("nine", "9"),
        ("ten", "10"),
        ("twenty", "20"),
        ("thirty", "30"),
        ("forty", "40"),
        ("fifty", "50"),
        ("sixty", "60"),
        ("seventy", "70"),
        ("eighty", "80"),
        ("ninety", "90"),
        ("hundred", "100"),
        ("doua", "2"),
        ("trei", "3"),
        ("patru", "4"),
        ("cinci", "5"),
        ("sase", "6"),
        ("sapte", "7"),
        ("opt", "8"),
        ("noua", "9"),
        ("zece", "10"),
        ("douazeci", "20"),
        ("treizeci", "30"),
        ("patruzeci", "40"),
        ("cincizeci", "50"),
        ("saizeci", "60"),
        ("saptezeci", "70"),
        ("optzeci", "80"),
        ("nouazeci", "90"),
    ];
    for w in fold(s).split(|c: char| !c.is_alphanumeric()) {
        if let Some((_, d)) = SPELLED.iter().find(|(k, _)| *k == w) {
            n.insert(d.to_string());
        }
    }
    n
}

fn negated(s: &str) -> bool {
    let f = fold(s);
    f.split(|c: char| !c.is_alphanumeric())
        .filter(|w| NEG.contains(w))
        .count()
        % 2
        == 1
        || f.contains("n't")
}

fn sentences(t: &str) -> Vec<&str> {
    t.split(['.', '!', '?', '\n'])
        .map(str::trim)
        .filter(|s| (15..=500).contains(&s.chars().count()))
        .collect()
}

/// Where one sentence stands towards the claim; None when it is about something else.
pub fn stance(claim: &str, sentence: &str) -> Option<(f64, &'static str)> {
    let cw = words(claim);
    if cw.is_empty() {
        return None;
    }
    let sw = words(sentence);
    let overlap = cw.iter().filter(|w| sw.contains(*w)).count() as f64 / cw.len() as f64;
    if overlap < 0.5 {
        return None;
    }
    let (cn, sn) = (numbers(claim), numbers(sentence));
    let why = if !cn.is_empty() && !sn.is_empty() && cn.is_disjoint(&sn) {
        "number differs"
    } else if negated(claim) != negated(sentence) {
        "negation differs"
    } else {
        "agrees"
    };
    Some((overlap, why))
}

fn side(mut ev: Vec<Evidence>, texts: &[(String, String)]) -> Side {
    ev.sort_by(|a, b| {
        b.overlap
            .partial_cmp(&a.overlap)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(b.mtime.cmp(&a.mtime))
            .then(a.path.cmp(&b.path))
    });
    let paths: BTreeSet<&String> = ev.iter().map(|e| &e.path).collect();
    let mine: Vec<(String, String)> = texts
        .iter()
        .filter(|(p, _)| paths.contains(p))
        .cloned()
        .collect();
    // every pair of near-copies removes one independent source
    let copies = crate::insight::dupes(&mine, 0.6);
    let mut merged: BTreeSet<&String> = BTreeSet::new();
    for d in &copies {
        merged.insert(&d.b_path);
    }
    Side {
        documents: paths.len(),
        independent: paths.len().saturating_sub(merged.len()),
        newest: ev.iter().map(|e| e.mtime).max().unwrap_or(0),
        evidence: ev.into_iter().take(20).collect(),
    }
}

pub fn case(lib: &Library, claim: &str, group: Option<&str>) -> Res<Case> {
    let claim = claim.trim();
    let cw = words(claim);
    if cw.is_empty() {
        return Err("write a statement with at least one word of four letters or more".into());
    }
    let q = cw.iter().take(10).cloned().collect::<Vec<_>>().join(" OR ");
    let hits = lib
        .search(
            &q,
            &Filter {
                limit: Some(30),
                group: group.map(String::from),
                ..Default::default()
            },
        )
        .unwrap_or_default();
    let ids: Vec<i64> = hits
        .iter()
        .map(|h| h.id)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let docs = lib.docs_by_id(&ids);
    let mut texts = vec![];
    let (mut pro, mut contra) = (vec![], vec![]);
    for d in &docs {
        let text = lib.text_of(d.id);
        // the best sentence of each kind per document: one document is one voice
        let mut best: [Option<Evidence>; 2] = [None, None];
        for s in sentences(&text) {
            if let Some((overlap, why)) = stance(claim, s) {
                let slot = (why != "agrees") as usize;
                if best[slot].as_ref().is_none_or(|b| overlap > b.overlap) {
                    best[slot] = Some(Evidence {
                        path: d.path.clone(),
                        sentence: s.to_string(),
                        overlap: (overlap * 100.0).round() / 100.0,
                        mtime: d.mtime,
                        why,
                    });
                }
            }
        }
        let [a, b] = best;
        pro.extend(a);
        contra.extend(b);
        texts.push((d.path.clone(), text));
    }
    let (pro, contra) = (side(pro, &texts), side(contra, &texts));
    let verdict = match (pro.independent, contra.independent) {
        (0, 0) => "no evidence",
        (_, 0) => "supported",
        (0, _) => "contradicted",
        _ => "contested",
    };
    Ok(Case {
        claim: claim.to_string(),
        pro,
        contra,
        verdict,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_different_number_speaks_against_the_claim() {
        let c = "The payment terms are thirty days";
        assert_eq!(
            stance(c, "The payment terms are thirty days after the invoice")
                .unwrap()
                .1,
            "agrees"
        );
        assert_eq!(
            stance(c, "Our payment terms are sixty days").unwrap().1,
            "number differs"
        );
        assert_eq!(
            stance(c, "The payment terms are 60 days").unwrap().1,
            "number differs"
        );
        assert_eq!(
            stance(c, "The payment terms are 30 days").unwrap().1,
            "agrees"
        );
        assert!(stance(c, "The weather was fine in March").is_none());
    }

    #[test]
    fn a_negation_speaks_against_the_claim() {
        let c = "The supplier delivers the goods";
        assert_eq!(
            stance(c, "The supplier never delivers the goods on time")
                .unwrap()
                .1,
            "negation differs"
        );
        assert_eq!(
            stance(
                "Furnizorul nu livrează marfa",
                "Furnizorul livrează marfa în zece zile"
            )
            .unwrap()
            .1,
            "negation differs"
        );
    }
}

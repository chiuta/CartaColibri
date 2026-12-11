//! The night shift: while nobody waits, every new document gets a "card" — a summary, the
//! questions it answers, and the dates, amounts and addresses found in it. By day the cards
//! answer in an instant, and the slow model is only needed for what the cards do not cover.
use crate::carta::{self, Backend, Options};
use crate::library::{Doc, Library, Res, fold};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::time::Instant;

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Card {
    pub path: String,
    /// modification time and size of the document the card was made from
    pub mtime: i64,
    pub size: i64,
    pub made_at: u64,
    pub model: String,
    pub summary: String,
    #[serde(default)]
    pub questions: Vec<String>,
    #[serde(default)]
    pub dates: Vec<String>,
    #[serde(default)]
    pub amounts: Vec<String>,
    #[serde(default)]
    pub contacts: Vec<String>,
}

fn dir(lib: &Library) -> PathBuf {
    lib.home.join("cards")
}

fn file(lib: &Library, path: &str) -> PathBuf {
    use sha1::{Digest, Sha1};
    dir(lib).join(format!(
        "{}.json",
        hex::encode(Sha1::digest(path.as_bytes()))
    ))
}

pub fn card_of(lib: &Library, path: &str) -> Option<Card> {
    serde_json::from_str(&std::fs::read_to_string(file(lib, path)).ok()?).ok()
}

fn fresh(c: &Card, d: &Doc) -> bool {
    c.mtime == d.mtime && c.size == d.size
}

/// Documents with text that have no card yet, or whose card is older than the file; newest first.
pub fn pending(lib: &Library, group: Option<&str>) -> Res<Vec<Doc>> {
    let mut d: Vec<Doc> = lib
        .documents(group)?
        .into_iter()
        .filter(|d| d.chars > 0 && !card_of(lib, &d.path).is_some_and(|c| fresh(&c, d)))
        .collect();
    d.sort_by_key(|d| std::cmp::Reverse(d.mtime));
    Ok(d)
}

pub fn all_cards(lib: &Library) -> Vec<Card> {
    let Ok(rd) = std::fs::read_dir(dir(lib)) else {
        return vec![];
    };
    let mut v: Vec<Card> = rd
        .flatten()
        .filter_map(|e| serde_json::from_str(&std::fs::read_to_string(e.path()).ok()?).ok())
        .collect();
    v.sort_by(|a: &Card, b: &Card| a.path.cmp(&b.path));
    v
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// The summary without the scaffolding a task adds around it: source headings and the list of
/// sources at the end (the card already says which document it belongs to).
fn tidy(summary: &str) -> String {
    let body = summary.split("\n---\n").next().unwrap_or(summary);
    let cite = regex::Regex::new(r"\s*\[S\d+(?:\s*[,;]\s*S\d+)*\]").unwrap();
    body.lines()
        .filter(|l| !(l.trim_start().starts_with('#') && l.contains("[S")))
        .map(|l| cite.replace_all(l, "").into_owned())
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string()
}

/// Lines of an FAQ answer that are questions.
fn questions_in(faq: &str) -> Vec<String> {
    faq.lines()
        .map(|l| {
            l.trim()
                .trim_start_matches(['-', '*', '#', ' '])
                .trim_matches('*')
                .trim()
        })
        .filter(|l| l.ends_with('?') && l.chars().count() > 8)
        .map(|l| {
            let l = l.trim_start_matches("Q:").trim();
            // "Q1. What …" → "What …"
            match l.split_once(". ") {
                Some((n, rest))
                    if n.starts_with('Q') && n[1..].chars().all(|c| c.is_ascii_digit()) =>
                {
                    rest.trim()
                }
                _ => l,
            }
            .to_string()
        })
        .take(8)
        .collect()
}

/// Makes the card of one document: one model call for the summary, a second for the questions
/// (skipped with `quick`). Dates, amounts and contacts are found without the model.
pub fn make_card(lib: &Library, be: &Backend, d: &Doc, quick: bool) -> Res<Card> {
    let one = std::slice::from_ref(d);
    let summary = carta::run(lib, "summarize", one, be, &Options::default(), &mut |_| {})?;
    let questions = if quick {
        vec![]
    } else {
        carta::run(lib, "faq", one, be, &Options::default(), &mut |_| {})
            .map(|t| questions_in(&t))
            .unwrap_or_default()
    };
    let text = lib.text_of(d.id);
    let ents = crate::insight::entities(&text);
    let of = |k: &str| -> Vec<String> {
        ents.iter()
            .filter(|e| e.kind == k)
            .map(|e| e.value.clone())
            .take(40)
            .collect()
    };
    let mut contacts = of("email");
    contacts.extend(of("phone"));
    let c = Card {
        path: d.path.clone(),
        mtime: d.mtime,
        size: d.size,
        made_at: now(),
        model: if be.mock {
            "offline (no model)".into()
        } else {
            be.model.clone().unwrap_or_else(|| "engine default".into())
        },
        summary: tidy(&summary),
        questions,
        dates: of("date"),
        amounts: of("money"),
        contacts,
    };
    std::fs::create_dir_all(dir(lib)).map_err(|e| e.to_string())?;
    let f = file(lib, &d.path);
    let tmp = f.with_extension("tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(&c).unwrap()).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &f).map_err(|e| e.to_string())?;
    Ok(c)
}

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Shift {
    pub made: usize,
    pub failed: usize,
    pub left: usize,
    pub seconds: u64,
    /// why the shift ended: `done`, `limit`, `time`, `stopped`
    pub ended: &'static str,
}

/// Works through the pending documents until there are none, `max` cards are made, or `minutes`
/// have passed. A card in progress is always finished; nothing is left half-written.
#[allow(clippy::too_many_arguments)]
pub fn run(
    lib: &Library,
    be: &Backend,
    group: Option<&str>,
    max: Option<usize>,
    minutes: Option<u64>,
    quick: bool,
    stop: &std::sync::atomic::AtomicBool,
    log: &mut dyn FnMut(&str),
) -> Res<Shift> {
    let t0 = Instant::now();
    let todo = pending(lib, group)?;
    let mut s = Shift {
        left: todo.len(),
        ended: "done",
        ..Default::default()
    };
    for d in &todo {
        if stop.load(std::sync::atomic::Ordering::SeqCst) {
            s.ended = "stopped";
            break;
        }
        if max.is_some_and(|m| s.made >= m) {
            s.ended = "limit";
            break;
        }
        if minutes.is_some_and(|m| t0.elapsed().as_secs() >= m * 60) {
            s.ended = "time";
            break;
        }
        match make_card(lib, be, d, quick) {
            Ok(_) => {
                s.made += 1;
                log(&format!("card: {}", d.path));
            }
            Err(e) => {
                s.failed += 1;
                log(&format!("no card for {}: {e}", d.path));
            }
        }
        s.left -= 1;
    }
    s.seconds = t0.elapsed().as_secs();
    Ok(s)
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct CardHit {
    pub path: String,
    pub score: u32,
    pub summary: String,
    /// the card's question closest to what was asked, if any
    pub question: Option<String>,
}

fn words(s: &str) -> BTreeSet<String> {
    fold(s)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() >= 4)
        .map(String::from)
        .collect()
}

/// Instant answer from the cards alone: the cards that share most words with the question.
/// A word in one of the card's questions counts double. No model is called.
pub fn ask_cards(cards: &[Card], q: &str, k: usize) -> Vec<CardHit> {
    let qw = words(q);
    if qw.is_empty() {
        return vec![];
    }
    let mut out: Vec<CardHit> = cards
        .iter()
        .filter_map(|c| {
            let sw = words(&c.summary);
            let mut score = qw.iter().filter(|w| sw.contains(*w)).count() as u32;
            let mut best: Option<(u32, &String)> = None;
            for cq in &c.questions {
                let cw = words(cq);
                let n = qw.iter().filter(|w| cw.contains(*w)).count() as u32;
                if n > 0 && best.is_none_or(|b| n > b.0) {
                    best = Some((n, cq));
                }
            }
            score += best.map(|b| b.0 * 2).unwrap_or(0);
            (score > 0).then(|| CardHit {
                path: c.path.clone(),
                score,
                summary: c.summary.clone(),
                question: best.map(|b| b.1.clone()),
            })
        })
        .collect();
    out.sort_by(|a, b| b.score.cmp(&a.score).then(a.path.cmp(&b.path)));
    out.truncate(k.max(1));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn questions_are_picked_out_of_an_faq() {
        let q = questions_in(
            "## FAQ\n- **When is payment due?**\n  Thirty days. [S1]\n- Q: Who delivers the goods?\nok?",
        );
        assert_eq!(q, vec!["When is payment due?", "Who delivers the goods?"]);
        assert_eq!(
            questions_in("- Q1. What about the invoice?"),
            vec!["What about the invoice?"]
        );
    }

    #[test]
    fn a_summary_is_kept_without_headings_citations_and_the_source_list() {
        let t = tidy(
            "## [S1] contract.txt\n- Payment in thirty days. [S1]\n\n---\n**Sources**\n- [S1] /a/contract.txt",
        );
        assert_eq!(t, "- Payment in thirty days.");
    }

    #[test]
    fn the_card_that_shares_most_words_answers_first() {
        let c = |p: &str, s: &str, q: &[&str]| Card {
            path: p.into(),
            summary: s.into(),
            questions: q.iter().map(|x| x.to_string()).collect(),
            ..Default::default()
        };
        let cards = vec![
            c(
                "a",
                "Lease of the apartment, rent due monthly.",
                &["When is the rent due?"],
            ),
            c(
                "b",
                "Delivery of goods and payment terms.",
                &["When is payment due?"],
            ),
        ];
        let h = ask_cards(&cards, "when is the payment due", 5);
        assert_eq!(h[0].path, "b");
        assert_eq!(h[0].question.as_deref(), Some("When is payment due?"));
        assert!(ask_cards(&cards, "zebra", 5).is_empty());
    }
}

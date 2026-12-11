//! The library's own exam: questions are made from sentences of your documents, so the document
//! that must come back is known, and every search mode can be graded on *your* library.
//! It measures whether the right document is found (and, with `answers`, whether an answer is
//! grounded in its sources). It does not measure whether a model's wording is true.
use crate::carta::{Backend, ChatSession};
use crate::library::{Library, Res, fold};
use crate::semantic::{self, EvalCase, EvalRow, Mode};
use serde::Serialize;
use std::collections::{BTreeSet, HashMap};

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Question {
    pub q: String,
    pub expect: String,
    pub sentence: String,
}

fn words(s: &str) -> Vec<String> {
    fold(s)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() >= 4 && !w.chars().all(|c| c.is_ascii_digit()))
        .map(String::from)
        .collect()
}

fn sentences(t: &str) -> Vec<&str> {
    t.split(['.', '!', '?', '\n'])
        .map(str::trim)
        .filter(|s| (40..=300).contains(&s.chars().count()))
        .collect()
}

/// Up to `n` questions, one per document, spread evenly over the library. A question is the few
/// most telling words of one sentence; words that occur in this document only are left out when
/// enough others remain, so the question is not a give-away.
pub fn make_questions(docs: &[(String, String)], n: usize) -> Vec<Question> {
    let mut df: HashMap<String, u32> = HashMap::new();
    for (_, t) in docs {
        for w in words(t).into_iter().collect::<BTreeSet<_>>() {
            *df.entry(w).or_default() += 1;
        }
    }
    let step = (docs.len() / n.max(1)).max(1);
    let mut out = vec![];
    for (path, text) in docs.iter().step_by(step) {
        if out.len() >= n {
            break;
        }
        let mut best: Option<(usize, Vec<String>, &str)> = None;
        for s in sentences(text) {
            let mut ws: Vec<String> = words(s)
                .into_iter()
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect();
            if ws.len() < 3 {
                continue;
            }
            ws.sort_by_key(|w| (df.get(w).copied().unwrap_or(1), w.clone()));
            let shared: Vec<String> = ws
                .iter()
                .filter(|w| df.get(*w).copied().unwrap_or(1) > 1)
                .cloned()
                .collect();
            let pick: Vec<String> = if shared.len() >= 4 { shared } else { ws };
            let pick: Vec<String> = pick.into_iter().take(6).collect();
            let score = pick.len();
            if best.as_ref().is_none_or(|b| score > b.0) {
                best = Some((score, pick, s));
            }
        }
        if let Some((_, pick, s)) = best {
            out.push(Question {
                q: pick.join(" "),
                expect: path.clone(),
                sentence: s.to_string(),
            });
        }
    }
    out
}

#[derive(Serialize, Clone, Debug, Default)]
pub struct AnswerExam {
    pub asked: usize,
    /// answers that were not the "not found" message
    pub found: usize,
    /// answers whose sources include the document the question came from
    pub right_source: usize,
    /// average grounding score (0..100) of the found answers
    pub avg_grounding: u32,
}

#[derive(Serialize, Clone, Debug, Default)]
pub struct Exam {
    pub documents: usize,
    pub questions: usize,
    pub rows: Vec<EvalRow>,
    pub notes: Vec<String>,
    /// 1..10, from the mean reciprocal rank of the best mode
    pub grade: f64,
    pub best_mode: Option<&'static str>,
    pub answers: Option<AnswerExam>,
    /// short codes: `ok`, `few_documents`, `run_embed`, `use_hybrid`, `use_semantic`, `weak_search`, `weak_grounding`
    pub advice: Vec<&'static str>,
    pub sample: Vec<Question>,
}

/// Runs the exam: `n` questions through every mode in `modes`; with `answers > 0` the first
/// `answers` questions are also put to the chat (one model call each).
pub fn run(
    lib: &Library,
    be: &Backend,
    embed_model: &str,
    group: Option<&str>,
    n: usize,
    modes: &[Mode],
    answers: usize,
) -> Res<Exam> {
    let docs = crate::insight::library_texts(lib, group)?;
    let qs = make_questions(&docs, n.clamp(1, 500));
    let mut ex = Exam {
        documents: docs.len(),
        questions: qs.len(),
        ..Default::default()
    };
    if qs.is_empty() {
        ex.advice.push("few_documents");
        return Ok(ex);
    }
    let cases: Vec<EvalCase> = qs
        .iter()
        .map(|q| EvalCase {
            q: q.q.clone(),
            expect: vec![q.expect.clone()],
        })
        .collect();
    let (rows, notes) = semantic::evaluate(lib, be, embed_model, &cases, modes)?;
    let best = rows.iter().max_by(|a, b| {
        a.mrr
            .partial_cmp(&b.mrr)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    if let Some(b) = best {
        ex.grade = ((1.0 + 9.0 * b.mrr) * 10.0).round() / 10.0;
        ex.best_mode = Some(b.mode);
        match b.mode {
            "hybrid" => ex.advice.push("use_hybrid"),
            "semantic" => ex.advice.push("use_semantic"),
            _ => {}
        }
        if b.mrr < 0.6 {
            ex.advice.push("weak_search");
        }
    }
    if rows.iter().all(|r| r.mode == "bm25") && modes.iter().any(|m| *m != Mode::Bm25) {
        ex.advice.push("run_embed");
    }
    if docs.len() < 5 {
        ex.advice.push("few_documents");
    }
    if answers > 0 {
        let mut a = AnswerExam::default();
        let mut sum = 0u32;
        for q in qs.iter().take(answers) {
            let mut cs = ChatSession::new(be.clone());
            cs.group = group.map(String::from);
            let Ok(r) = cs.ask(lib, &q.q) else { continue };
            a.asked += 1;
            if r.found {
                a.found += 1;
                let src: Vec<(String, String)> = r
                    .sources
                    .iter()
                    .map(|s| (s.label.clone(), s.passage.clone()))
                    .collect();
                sum += crate::insight::grounding(&r.answer, &src).score;
            }
            if r.sources.iter().any(|s| s.path == q.expect) {
                a.right_source += 1;
            }
        }
        a.avg_grounding = if a.found > 0 { sum / a.found as u32 } else { 0 };
        if a.found > 0 && a.avg_grounding < 60 {
            ex.advice.push("weak_grounding");
        }
        ex.answers = Some(a);
    }
    if ex.advice.is_empty() {
        ex.advice.push("ok");
    }
    ex.rows = rows;
    ex.notes = notes;
    ex.sample = qs.into_iter().take(5).collect();
    Ok(ex)
}

/// One plain line per advice code, for the command line.
pub fn advice_text(code: &str) -> &'static str {
    match code {
        "ok" => "search finds the right document for most questions",
        "few_documents" => "too few documents with full sentences for a meaningful exam",
        "run_embed" => "meaning search was not tested: run `cartacolibri embed` first",
        "use_hybrid" => "hybrid search did best here: use `search --mode hybrid`",
        "use_semantic" => "meaning search did best here: use `search --mode semantic`",
        "weak_search" => {
            "search often misses the right document: check OCR quality and skipped files"
        }
        "weak_grounding" => {
            "answers lean on words the sources do not contain: try a stronger model"
        }
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_question_comes_from_a_sentence_of_its_document() {
        let docs = vec![
            (
                "a.txt".to_string(),
                "The supplier delivers the ordered goods within ten working days of payment."
                    .to_string(),
            ),
            (
                "b.txt".to_string(),
                "The tenant returns the apartment keys before the last working days of March."
                    .to_string(),
            ),
        ];
        let q = make_questions(&docs, 10);
        assert_eq!(q.len(), 2);
        assert_eq!(q[0].expect, "a.txt");
        for w in q[0].q.split(' ') {
            assert!(fold(&docs[0].1).contains(w), "{w}");
        }
    }

    #[test]
    fn short_or_empty_documents_give_no_question() {
        let docs = vec![("a.txt".to_string(), "Hi. Ok.".to_string())];
        assert!(make_questions(&docs, 5).is_empty());
    }
}

//! The answer ladder: every question climbs only as far as it has to. Rung 1 is the offline
//! extractive answer (instant, no model); the next rungs are the models you name, smallest first.
//! The climb stops at the first rung whose answer is good enough.
use crate::carta::{Backend, ChatReply, ChatSession};
use crate::library::{Library, Res, fold};
use serde::Serialize;
use std::collections::BTreeSet;

#[derive(Serialize, Clone, Debug)]
pub struct Step {
    pub rung: String,
    pub ms: u128,
    pub found: bool,
    /// 0..100, how much of the answer is in its sources
    pub grounding: u32,
    /// 0..100, how many of the question's words the answer covers (decides the extractive rung)
    pub coverage: u32,
    pub enough: bool,
    pub error: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Climb {
    pub steps: Vec<Step>,
    /// index into `steps` of the answer that was kept
    pub chosen: Option<usize>,
    pub reply: Option<ChatReply>,
}

fn words(s: &str) -> BTreeSet<String> {
    fold(s)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() >= 4)
        .map(String::from)
        .collect()
}

/// Share (0..100) of the question's words that the answer contains.
pub fn coverage(question: &str, answer: &str) -> u32 {
    let q = words(question);
    if q.is_empty() {
        return 0;
    }
    let a = words(answer);
    (q.iter().filter(|w| a.contains(*w)).count() * 100 / q.len()) as u32
}

/// `rungs` are tried in order. A model's answer is enough when it is found in the documents and
/// its grounding is at least `min`. The extractive rung copies sentences, so its grounding is
/// always high: it is enough only when it also covers at least 3 of 4 words of the question.
pub fn climb(
    lib: &Library,
    rungs: &[(String, Backend)],
    q: &str,
    group: Option<&str>,
    lang: Option<&str>,
    min: u32,
) -> Res<Climb> {
    if rungs.is_empty() {
        return Err("the ladder needs at least one rung".into());
    }
    let mut steps = vec![];
    let mut best: Option<(u32, usize, ChatReply)> = None;
    for (i, (name, be)) in rungs.iter().enumerate() {
        let t0 = std::time::Instant::now();
        let mut cs = ChatSession::new(be.clone());
        cs.group = group.map(String::from);
        cs.answer_lang = lang.map(String::from);
        match cs.ask(lib, q) {
            Ok(r) => {
                let src: Vec<(String, String)> = r
                    .sources
                    .iter()
                    .map(|s| (s.label.clone(), s.passage.clone()))
                    .collect();
                let g = crate::insight::grounding(&r.answer, &src).score;
                let cov = coverage(q, &r.answer);
                let no_passages = r.sources.is_empty();
                let enough = r.found && g >= min && (!be.mock || cov >= 75);
                steps.push(Step {
                    rung: name.clone(),
                    ms: t0.elapsed().as_millis(),
                    found: r.found,
                    grounding: g,
                    coverage: cov,
                    enough,
                    error: None,
                });
                // a later rung wins ties: it is the stronger model
                let rank = if r.found { g.min(100) + 1 } else { 0 };
                if best.as_ref().is_none_or(|b| rank >= b.0) {
                    best = Some((rank, i, r));
                }
                // nothing was retrieved: a stronger model would have nothing to read either
                if enough || no_passages {
                    break;
                }
            }
            Err(e) => steps.push(Step {
                rung: name.clone(),
                ms: t0.elapsed().as_millis(),
                found: false,
                grounding: 0,
                coverage: 0,
                enough: false,
                error: Some(e),
            }),
        }
    }
    let (chosen, reply) = match best {
        Some((_, i, r)) => (Some(i), Some(r)),
        None => (None, None),
    };
    Ok(Climb {
        steps,
        chosen,
        reply,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coverage_counts_the_question_words_in_the_answer() {
        assert_eq!(
            coverage(
                "payment terms invoice",
                "The payment terms are thirty days."
            ),
            66
        );
        assert_eq!(coverage("what is it", "anything"), 0);
    }
}

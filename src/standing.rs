//! Standing questions: a question is saved, not a search. When the library changes, the question
//! is answered again, and you hear about it only if the answer is different — with the sentences
//! that changed and the documents that are new among its sources.
use crate::carta::{Backend, ChatSession};
use crate::library::{Library, Res};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Standing {
    pub name: String,
    pub question: String,
    #[serde(default)]
    pub group: Option<String>,
    #[serde(default)]
    pub lang: Option<String>,
    #[serde(default)]
    pub last_answer: Option<String>,
    #[serde(default)]
    pub last_sources: Vec<String>,
    #[serde(default)]
    pub last_run: u64,
    #[serde(default)]
    pub runs: u32,
}

pub const NAME_MAX: usize = 80;
pub const MAX_QUESTIONS: usize = 200;

fn file(lib: &Library) -> std::path::PathBuf {
    lib.home.join("standing.json")
}

pub fn list(lib: &Library) -> Vec<Standing> {
    std::fs::read_to_string(file(lib))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

fn store(lib: &Library, v: &[Standing]) -> Res<()> {
    let f = file(lib);
    let tmp = f.with_extension("tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(v).unwrap()).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &f).map_err(|e| e.to_string())
}

pub fn add(
    lib: &Library,
    name: &str,
    question: &str,
    group: Option<&str>,
    lang: Option<&str>,
) -> Res<()> {
    let name = name.trim();
    let question = question.trim();
    if name.is_empty() || name.chars().count() > NAME_MAX || name.chars().any(char::is_control) {
        return Err(format!("give a name of 1 to {NAME_MAX} characters"));
    }
    if question.is_empty() || question.chars().count() > 4000 {
        return Err("give a question of up to 4000 characters".into());
    }
    if let Some(g) = group
        && !lib.groups().contains_key(g)
    {
        return Err(format!("no such group: {g}"));
    }
    let mut v = list(lib);
    v.retain(|s| s.name != name);
    if v.len() >= MAX_QUESTIONS {
        return Err(format!("at most {MAX_QUESTIONS} standing questions"));
    }
    v.push(Standing {
        name: name.into(),
        question: question.into(),
        group: group.map(String::from),
        lang: lang.map(String::from),
        ..Default::default()
    });
    v.sort_by(|a, b| a.name.cmp(&b.name));
    store(lib, &v)
}

pub fn remove(lib: &Library, name: &str) -> Res<bool> {
    let mut v = list(lib);
    let n = v.len();
    v.retain(|s| s.name != name);
    store(lib, &v)?;
    Ok(v.len() != n)
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Report {
    pub name: String,
    pub question: String,
    /// `first` (answer recorded, nothing to compare) | `same` | `changed`
    pub status: &'static str,
    pub answer: String,
    /// sentences of the new answer that the previous one did not have
    pub added: Vec<String>,
    /// sentences of the previous answer that are gone
    pub removed: Vec<String>,
    /// documents among the sources now that were not there last time
    pub new_sources: Vec<String>,
}

/// Answers every standing question (or the one called `only`) again and compares with last time.
pub fn run(lib: &Library, be: &Backend, only: Option<&str>) -> Res<Vec<Report>> {
    let mut all = list(lib);
    if let Some(n) = only
        && !all.iter().any(|s| s.name == n)
    {
        return Err(format!("no standing question called '{n}'"));
    }
    let cite = regex::Regex::new(r"\s*\[S\d+(?:\s*[,;]\s*S\d+)*\]").unwrap();
    let mut out = vec![];
    for s in all.iter_mut().filter(|s| only.is_none_or(|n| n == s.name)) {
        let mut cs = ChatSession::new(be.clone());
        cs.group = s.group.clone();
        cs.answer_lang = s.lang.clone();
        let r = cs.ask(lib, &s.question)?;
        let sources: Vec<String> = r
            .sources
            .iter()
            .map(|x| x.path.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let (status, added, removed) = match &s.last_answer {
            None => ("first", vec![], vec![]),
            Some(prev) => {
                // source numbers move when a new document comes in: compare the words, not the labels
                let c = crate::insight::compare(
                    &cite.replace_all(prev, ""),
                    &cite.replace_all(&r.answer, ""),
                );
                if c.only_in_a.is_empty() && c.only_in_b.is_empty() {
                    ("same", vec![], vec![])
                } else {
                    ("changed", c.only_in_b, c.only_in_a)
                }
            }
        };
        let new_sources = if status == "first" {
            vec![]
        } else {
            sources
                .iter()
                .filter(|p| !s.last_sources.contains(p))
                .cloned()
                .collect()
        };
        out.push(Report {
            name: s.name.clone(),
            question: s.question.clone(),
            status,
            answer: r.answer.clone(),
            added,
            removed,
            new_sources,
        });
        s.last_answer = Some(r.answer);
        s.last_sources = sources;
        s.last_run = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        s.runs += 1;
    }
    store(lib, &all)?;
    Ok(out)
}

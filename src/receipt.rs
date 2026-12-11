//! The receipt of an answer: the question, the passages it cites and a SHA-256 of every source
//! file. Anyone with the same files can check — without any AI — that the files are unchanged
//! and that each cited passage really stands in its file.
//!
//! A receipt shows that an answer is consistent with certain files. It is not a signature: it
//! does not prove who made it or when.
use crate::carta::ChatReply;
use crate::library::fold;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

pub const VERSION: u32 = 1;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Source {
    pub label: String,
    pub path: String,
    pub size: u64,
    /// SHA-256 of the file; empty when the file could not be read when the receipt was made
    pub sha256: String,
    pub passage: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Receipt {
    pub version: u32,
    pub made_at: u64,
    pub question: String,
    pub answer: String,
    pub found: bool,
    pub model: String,
    /// 0..100
    pub grounding: u32,
    pub sources: Vec<Source>,
    /// SHA-256 over everything above: detects a receipt edited by hand
    pub seal: String,
}

const MAX_CHECKED: u64 = 512 * 1024 * 1024;

fn hex256(b: &[u8]) -> String {
    hex::encode(Sha256::digest(b))
}

fn seal_of(r: &Receipt) -> String {
    let mut h = Sha256::new();
    let mut put = |s: &str| {
        h.update((s.len() as u64).to_le_bytes());
        h.update(s.as_bytes());
    };
    put(&r.version.to_string());
    put(&r.made_at.to_string());
    put(&r.question);
    put(&r.answer);
    put(if r.found { "1" } else { "0" });
    put(&r.model);
    put(&r.grounding.to_string());
    for s in &r.sources {
        put(&s.label);
        put(&s.path);
        put(&s.size.to_string());
        put(&s.sha256);
        put(&s.passage);
    }
    hex::encode(h.finalize())
}

/// True when the receipt was not edited after it was made.
pub fn seal_intact(r: &Receipt) -> bool {
    r.version == VERSION && seal_of(r) == r.seal
}

pub fn make(question: &str, reply: &ChatReply, model: &str) -> Receipt {
    let gsrc: Vec<(String, String)> = reply
        .sources
        .iter()
        .map(|s| (s.label.clone(), s.passage.clone()))
        .collect();
    let sources = reply
        .sources
        .iter()
        .map(|s| {
            let data = std::fs::read(&s.path).ok();
            Source {
                label: s.label.clone(),
                path: s.path.clone(),
                size: data.as_ref().map(|d| d.len() as u64).unwrap_or(0),
                sha256: data.as_deref().map(hex256).unwrap_or_default(),
                passage: s.passage.clone(),
            }
        })
        .collect();
    let mut r = Receipt {
        version: VERSION,
        made_at: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0),
        question: question.to_string(),
        answer: reply.answer.clone(),
        found: reply.found,
        model: model.to_string(),
        grounding: crate::insight::grounding(&reply.answer, &gsrc).score,
        sources,
        seal: String::new(),
    };
    r.seal = seal_of(&r);
    r
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct SourceCheck {
    pub label: String,
    pub path: String,
    /// where the file was found (differs from `path` when looked up under `--root`)
    pub checked_at: Option<String>,
    /// `same` | `changed` | `missing` | `not recorded`
    pub file: &'static str,
    /// `found` | `not found` | `unreadable` | `not checked`
    pub passage: &'static str,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Check {
    pub seal_ok: bool,
    pub sources: Vec<SourceCheck>,
    /// `holds` (seal intact, every file the same, every passage found) | `partly` | `does not hold`
    pub verdict: &'static str,
}

fn norm(s: &str) -> String {
    fold(s)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// True when the passage stands in the text: whole, or at least 9 of 10 of its 6-word runs
/// (line breaks and hyphenation differ between two extractions of the same file).
pub fn passage_in(text: &str, passage: &str) -> bool {
    let (t, p) = (norm(text), norm(passage));
    if p.is_empty() {
        return false;
    }
    if t.contains(&p) {
        return true;
    }
    let w: Vec<&str> = p.split(' ').collect();
    if w.len() < 6 {
        return false;
    }
    let runs: Vec<String> = w.windows(6).map(|x| x.join(" ")).collect();
    let hit = runs.iter().filter(|r| t.contains(r.as_str())).count();
    hit * 10 >= runs.len() * 9
}

fn locate(path: &str, root: Option<&Path>) -> Option<PathBuf> {
    let p = PathBuf::from(path);
    if p.is_file() {
        return Some(p);
    }
    let root = root?;
    let name = path.rsplit(['/', '\\']).next()?;
    // same file name anywhere under the root (first match in name order), a few levels deep
    fn walk(dir: &Path, name: &str, depth: u8) -> Option<PathBuf> {
        let mut entries: Vec<_> = std::fs::read_dir(dir)
            .ok()?
            .flatten()
            .map(|e| e.path())
            .collect();
        entries.sort();
        for e in &entries {
            if e.is_file() && e.file_name().is_some_and(|n| n.to_string_lossy() == name) {
                return Some(e.clone());
            }
        }
        if depth == 0 {
            return None;
        }
        entries
            .iter()
            .filter(|e| e.is_dir())
            .find_map(|e| walk(e, name, depth - 1))
    }
    walk(root, name, 6)
}

/// Checks a receipt against the files on this computer. With `root`, a file that is not at its
/// recorded path is looked up by name under that folder (the checker's copy of the documents).
pub fn check(r: &Receipt, root: Option<&Path>, ocr: bool) -> Check {
    let seal_ok = seal_intact(r);
    let mut sources = vec![];
    for s in &r.sources {
        let at = locate(&s.path, root);
        let (file, passage) = match &at {
            None => ("missing", "not checked"),
            Some(p) => {
                // a receipt may come from anyone: a huge file is not read into memory
                let big = std::fs::metadata(p).is_ok_and(|m| m.len() > MAX_CHECKED);
                let file = match if big {
                    Err(std::io::Error::other("too large"))
                } else {
                    std::fs::read(p)
                } {
                    Ok(_) if s.sha256.is_empty() => "not recorded",
                    Ok(d) if hex256(&d) == s.sha256 => "same",
                    Ok(_) => "changed",
                    Err(_) => "missing",
                };
                let ext = p
                    .extension()
                    .map(|e| format!(".{}", e.to_string_lossy().to_lowercase()))
                    .unwrap_or_default();
                let passage = match if big {
                    Err("too large".to_string())
                } else {
                    crate::extract::extract_safe(p, &ext, ocr)
                } {
                    Ok(parts) => {
                        let text: String = parts
                            .iter()
                            .map(|(_, t)| t.as_str())
                            .collect::<Vec<_>>()
                            .join("\n");
                        let cut: String = s.passage.chars().take(20_000).collect();
                        if passage_in(&text, &cut) {
                            "found"
                        } else {
                            "not found"
                        }
                    }
                    Err(_) => "unreadable",
                };
                (file, passage)
            }
        };
        sources.push(SourceCheck {
            label: s.label.clone(),
            path: s.path.clone(),
            checked_at: at.map(|p| p.to_string_lossy().into_owned()),
            file,
            passage,
        });
    }
    let all = sources
        .iter()
        .all(|s| s.file == "same" && s.passage == "found");
    let any = sources.iter().any(|s| s.passage == "found");
    let verdict = if seal_ok && all {
        "holds"
    } else if seal_ok && any {
        "partly"
    } else {
        "does not hold"
    };
    Check {
        seal_ok,
        sources,
        verdict,
    }
}

pub fn parse(text: &str) -> Result<Receipt, String> {
    serde_json::from_str(text.trim_start_matches('\u{feff}'))
        .map_err(|e| format!("not a CartaColibri receipt: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::carta::ChatSource;

    fn reply(path: &str, passage: &str) -> ChatReply {
        ChatReply {
            answer: "Payment is due in thirty days. [S1]".into(),
            found: true,
            sources: vec![ChatSource {
                label: "S1".into(),
                path: path.into(),
                passage: passage.into(),
            }],
            checks: vec![],
            note: None,
        }
    }

    #[test]
    fn a_receipt_holds_until_the_file_or_the_receipt_changes() {
        let t = tempfile::tempdir().unwrap();
        let f = t.path().join("contract.txt");
        std::fs::write(
            &f,
            "The payment terms are thirty days after the invoice date.",
        )
        .unwrap();
        let r = make(
            "when?",
            &reply(&f.to_string_lossy(), "payment terms are thirty days"),
            "mock",
        );
        assert_eq!(check(&r, None, false).verdict, "holds");

        let mut edited = r.clone();
        edited.answer = "Payment is due in sixty days. [S1]".into();
        let c = check(&edited, None, false);
        assert!(!c.seal_ok);
        assert_eq!(c.verdict, "does not hold");

        std::fs::write(&f, "The payment terms are sixty days.").unwrap();
        let c = check(&r, None, false);
        assert_eq!(c.sources[0].file, "changed");
        assert_eq!(c.sources[0].passage, "not found");
        assert_eq!(c.verdict, "does not hold");
    }

    #[test]
    fn a_copy_of_the_files_elsewhere_is_found_by_name() {
        let t = tempfile::tempdir().unwrap();
        let mine = t.path().join("mine");
        let theirs = t.path().join("theirs/deep");
        std::fs::create_dir_all(&mine).unwrap();
        std::fs::create_dir_all(&theirs).unwrap();
        let text = "The supplier delivers the goods within ten days.";
        std::fs::write(mine.join("offer.txt"), text).unwrap();
        std::fs::write(theirs.join("offer.txt"), text).unwrap();
        let r = make(
            "q",
            &reply(
                &mine.join("offer.txt").to_string_lossy(),
                "delivers the goods within ten days",
            ),
            "mock",
        );
        std::fs::remove_file(mine.join("offer.txt")).unwrap();
        assert_eq!(check(&r, None, false).sources[0].file, "missing");
        let c = check(&r, Some(&t.path().join("theirs")), false);
        assert_eq!(c.verdict, "holds", "{c:?}");
    }

    #[test]
    fn a_passage_survives_different_line_breaks() {
        assert!(passage_in(
            "The  payment\nterms are thirty days after the invoice date, as agreed.",
            "payment terms are thirty days after the invoice date"
        ));
        assert!(!passage_in(
            "The payment terms are sixty days.",
            "payment terms are thirty days after the invoice date"
        ));
    }
}

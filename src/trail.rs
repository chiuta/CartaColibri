//! The thread of a document: how it came into the library and what happened to it since —
//! photographed and sent over, straightened in LegatorOCR, saved from the web, indexed, renamed,
//! cited in an answer. Recorded events are facts; a few steps are worked out from the file's
//! place or name and are marked as guesses.
use crate::library::Library;
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::Path;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Event {
    /// Unix seconds
    pub t: i64,
    pub path: String,
    /// `uploaded`, `saved from the web`, `arrived from LegatorOCR`, `imported`, `renamed`,
    /// `cited in an answer`, `card made`, `handwriting corrected`, `indexed`, `file last changed`,
    /// `came through PORUMBEL`, `noted in MindStorm`, `read by OCR`
    pub event: String,
    #[serde(default)]
    pub detail: String,
    /// true when the step was worked out, not recorded
    #[serde(default)]
    pub guess: bool,
}

fn file(home: &Path) -> std::path::PathBuf {
    home.join("trail.jsonl")
}

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

const MAX_FILE: u64 = 20 * 1024 * 1024;

/// Appends one event. Never fails the caller: the trail is a convenience, not a ledger.
pub fn record(home: &Path, path: &str, event: &str, detail: &str) {
    let f = file(home);
    // a runaway log is cut back to its newer half
    if std::fs::metadata(&f).is_ok_and(|m| m.len() > MAX_FILE)
        && let Ok(t) = std::fs::read_to_string(&f)
    {
        let keep: Vec<&str> = t.lines().collect();
        let _ = std::fs::write(&f, keep[keep.len() / 2..].join("\n") + "\n");
    }
    let e = Event {
        t: now(),
        path: path.to_string(),
        event: event.to_string(),
        detail: detail.chars().take(300).collect(),
        guess: false,
    };
    if let Ok(mut o) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&f)
    {
        let _ = writeln!(o, "{}", serde_json::to_string(&e).unwrap());
    }
}

/// Like [`record`], at most once a day for the same path and event (for frequent things such as
/// being cited).
pub fn record_daily(home: &Path, path: &str, event: &str, detail: &str) {
    let day = now() / 86_400;
    let seen = recorded(home)
        .iter()
        .rev()
        .take(2000)
        .any(|e| e.path == path && e.event == event && e.t / 86_400 == day);
    if !seen {
        record(home, path, event, detail);
    }
}

pub fn recorded(home: &Path) -> Vec<Event> {
    std::fs::read_to_string(file(home))
        .map(|t| {
            t.lines()
                .filter_map(|l| serde_json::from_str(l).ok())
                .collect()
        })
        .unwrap_or_default()
}

/// The steps that can be worked out from where the file is and what it is called.
pub fn guesses(path: &str, mtime: i64) -> Vec<Event> {
    let low = path.to_lowercase().replace('\\', "/");
    let mut out = vec![];
    let mut g = |event: &str, detail: &str| {
        out.push(Event {
            t: mtime,
            path: path.to_string(),
            event: event.to_string(),
            detail: detail.to_string(),
            guess: true,
        })
    };
    if low.contains("porumbel") || low.contains("/opencamera/") {
        g(
            "came through PORUMBEL",
            "the file is in a PORUMBEL or Open Camera folder",
        );
    }
    if low.contains("/from-legatorocr/") {
        g(
            "arrived from LegatorOCR",
            "the file is in the from-legatorocr folder",
        );
    }
    if low.contains("mindstorm") {
        g(
            "noted in MindStorm",
            "the file name or folder mentions MindStorm",
        );
    }
    if low.ends_with(".ocr.txt") || low.ends_with(".ocr.pdf") {
        g(
            "read by OCR",
            "the file is an OCR result saved beside a picture",
        );
    }
    out
}

/// Everything known about one document, oldest first. Renames are followed backwards, so the
/// events recorded under an earlier name are included.
pub fn trail(lib: &Library, path: &str) -> Vec<Event> {
    let all = recorded(&lib.home);
    let mut names = vec![path.to_string()];
    // a rename is recorded on the new path with the old one in `detail`
    loop {
        let last = names.last().unwrap().clone();
        match all
            .iter()
            .find(|e| e.event == "renamed" && e.path == last && !names.contains(&e.detail))
        {
            Some(e) if !e.detail.is_empty() && names.len() < 50 => names.push(e.detail.clone()),
            _ => break,
        }
    }
    let mut out: Vec<Event> = all
        .into_iter()
        .filter(|e| names.contains(&e.path))
        .collect();
    let doc = lib
        .documents(None)
        .unwrap_or_default()
        .into_iter()
        .find(|d| d.path == path);
    if let Some(d) = &doc {
        out.push(Event {
            t: d.mtime,
            path: path.to_string(),
            event: "file last changed".into(),
            detail: String::new(),
            guess: false,
        });
        if let Some(t) = lib.indexed_at(path) {
            out.push(Event {
                t,
                path: path.to_string(),
                event: "indexed".into(),
                detail: format!("{} characters", d.chars),
                guess: false,
            });
        }
        // a guess is dropped when the same step was recorded
        for g in guesses(path, d.mtime) {
            if !out.iter().any(|e| e.event == g.event && !e.guess) {
                out.push(g);
            }
        }
    }
    out.sort_by(|a, b| a.t.cmp(&b.t).then(a.event.cmp(&b.event)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn events_are_kept_and_frequent_ones_only_once_a_day() {
        let t = tempfile::tempdir().unwrap();
        record(t.path(), "/a/x.pdf", "uploaded", "");
        record_daily(t.path(), "/a/x.pdf", "cited in an answer", "q1");
        record_daily(t.path(), "/a/x.pdf", "cited in an answer", "q2");
        let e = recorded(t.path());
        assert_eq!(e.len(), 2);
        assert_eq!(e[1].detail, "q1");
    }

    #[test]
    fn the_place_of_a_file_gives_marked_guesses() {
        let g = guesses("/home/a/PORUMBEL/inbox/IMG_1.ocr.txt", 5);
        let names: Vec<&str> = g.iter().map(|e| e.event.as_str()).collect();
        assert_eq!(names, vec!["came through PORUMBEL", "read by OCR"]);
        assert!(g.iter().all(|e| e.guess && e.t == 5));
        assert!(guesses("/home/a/docs/contract.pdf", 5).is_empty());
    }
}

//! Your handwriting, learned from corrections. Every writer ("hand") has a profile: the words
//! you corrected in one letter are passed to the model as known spellings for the next pages of
//! the same hand, and a word that was misread the same way before is put right afterwards.
//! Nothing is trained and nothing leaves the computer.
use crate::library::Res;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

pub const DEFAULT_HAND: &str = "default";
pub const MAX_CORRECTIONS: usize = 2000;

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Correction {
    pub wrong: String,
    pub right: String,
    #[serde(default)]
    pub count: u32,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Hands {
    /// hand name → its corrections
    #[serde(default)]
    pub hands: BTreeMap<String, Vec<Correction>>,
    /// document path → hand name (documents not listed belong to `default`)
    #[serde(default)]
    pub docs: BTreeMap<String, String>,
}

fn file(home: &Path) -> std::path::PathBuf {
    home.join("hands.json")
}

pub fn load(home: &Path) -> Hands {
    std::fs::read_to_string(file(home))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

fn store(home: &Path, h: &Hands) -> Res<()> {
    let f = file(home);
    let tmp = f.with_extension("tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(h).unwrap()).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &f).map_err(|e| e.to_string())
}

/// One word or short phrase: no line breaks, control characters or prompt delimiters.
fn clean(w: &str) -> Res<String> {
    let w = w.trim();
    if w.is_empty()
        || w.chars().count() > 60
        || w.chars()
            .any(|c| c.is_control() || matches!(c, '<' | '>' | '[' | ']' | '{' | '}' | '`'))
    {
        return Err("give a word or short phrase of up to 60 characters, without brackets".into());
    }
    Ok(w.to_string())
}

fn clean_name(n: &str) -> Res<String> {
    let n = n.trim();
    if n.is_empty()
        || n.chars().count() > 40
        || n.chars().any(|c| c.is_control() || c == '/' || c == '\\')
    {
        return Err("give the hand a name of up to 40 characters".into());
    }
    Ok(n.to_string())
}

pub fn hand_of(h: &Hands, path: &str) -> String {
    h.docs
        .get(path)
        .cloned()
        .unwrap_or_else(|| DEFAULT_HAND.into())
}

/// Says which writer a document belongs to.
pub fn assign(home: &Path, path: &str, hand: &str) -> Res<()> {
    let hand = clean_name(hand)?;
    let mut h = load(home);
    h.hands.entry(hand.clone()).or_default();
    h.docs.insert(path.to_string(), hand);
    store(home, &h)
}

/// Records that this hand's `wrong` reading should have been `right`.
pub fn correct(home: &Path, hand: &str, wrong: &str, right: &str) -> Res<u32> {
    let (hand, wrong, right) = (clean_name(hand)?, clean(wrong)?, clean(right)?);
    if wrong == right {
        return Err("the wrong and the right reading are the same".into());
    }
    let mut h = load(home);
    let list = h.hands.entry(hand).or_default();
    let n = match list.iter_mut().find(|c| c.wrong == wrong) {
        Some(c) => {
            c.right = right;
            c.count += 1;
            c.count
        }
        None => {
            if list.len() >= MAX_CORRECTIONS {
                return Err(format!(
                    "a hand keeps at most {MAX_CORRECTIONS} corrections"
                ));
            }
            list.push(Correction {
                wrong,
                right,
                count: 1,
            });
            1
        }
    };
    store(home, &h)?;
    Ok(n)
}

pub fn forget(home: &Path, hand: &str, wrong: &str) -> Res<bool> {
    let mut h = load(home);
    let Some(list) = h.hands.get_mut(hand) else {
        return Ok(false);
    };
    let n = list.len();
    list.retain(|c| c.wrong != wrong);
    let gone = list.len() != n;
    store(home, &h)?;
    Ok(gone)
}

/// The right spellings of a hand, most corrected first: handed to the model as words that
/// probably appear.
pub fn known_words(h: &Hands, hand: &str) -> Vec<String> {
    let mut c: Vec<&Correction> = h
        .hands
        .get(hand)
        .map(|v| v.iter().collect())
        .unwrap_or_default();
    c.sort_by(|a, b| b.count.cmp(&a.count).then(a.right.cmp(&b.right)));
    let mut out: Vec<String> = vec![];
    for x in c {
        if !out.contains(&x.right) {
            out.push(x.right.clone());
        }
        if out.len() >= 60 {
            break;
        }
    }
    out
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric()
}

/// Replaces every whole-word occurrence of a known misreading. Returns the text and how many
/// replacements were made. A reading marked doubtful (`[?word]`) is corrected too.
pub fn apply(text: &str, corrections: &[Correction]) -> (String, usize) {
    let mut out = text.to_string();
    let mut total = 0;
    // longer misreadings first, so "rnai" is not broken up by a rule for "rn"
    let mut c: Vec<&Correction> = corrections.iter().collect();
    c.sort_by_key(|x| std::cmp::Reverse(x.wrong.chars().count()));
    for x in c {
        let mut res = String::with_capacity(out.len());
        let mut rest = out.as_str();
        while let Some(i) = rest.find(&x.wrong) {
            let before = rest[..i].chars().next_back();
            let after = rest[i + x.wrong.len()..].chars().next();
            let whole = !before.is_some_and(is_word_char) && !after.is_some_and(is_word_char);
            res.push_str(&rest[..i]);
            if whole {
                res.push_str(&x.right);
                total += 1;
            } else {
                res.push_str(&x.wrong);
            }
            rest = &rest[i + x.wrong.len()..];
        }
        res.push_str(rest);
        out = res;
    }
    (out, total)
}

/// What the reading of `path` should use: (known words for the prompt, corrections to apply).
pub fn for_document(home: &Path, path: &Path) -> (Vec<String>, Vec<Correction>) {
    let h = load(home);
    let hand = hand_of(&h, &path.to_string_lossy());
    (
        known_words(&h, &hand),
        h.hands.get(&hand).cloned().unwrap_or_default(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_correction_is_applied_to_whole_words_only() {
        let c = vec![
            Correction {
                wrong: "Marna".into(),
                right: "Mama".into(),
                count: 1,
            },
            Correction {
                wrong: "rn".into(),
                right: "m".into(),
                count: 1,
            },
        ];
        let (t, n) = apply("Dragă Marna, [?Marna] și Marnaia. rn", &c);
        assert_eq!(t, "Dragă Mama, [?Mama] și Marnaia. m");
        assert_eq!(n, 3);
    }

    #[test]
    fn corrections_belong_to_a_hand_and_count_repeats() {
        let t = tempfile::tempdir().unwrap();
        assert_eq!(
            correct(t.path(), "bunicul", "Bucuresci", "București").unwrap(),
            1
        );
        assert_eq!(
            correct(t.path(), "bunicul", "Bucuresci", "București").unwrap(),
            2
        );
        correct(t.path(), "default", "x1", "xi").unwrap();
        assign(t.path(), "/a/letter.jpg", "bunicul").unwrap();
        let (words, corr) = for_document(t.path(), Path::new("/a/letter.jpg"));
        assert_eq!(words, vec!["București"]);
        assert_eq!(corr.len(), 1);
        let (words, _) = for_document(t.path(), Path::new("/a/other.jpg"));
        assert_eq!(words, vec!["xi"]);
        assert!(correct(t.path(), "bunicul", "a[b", "c").is_err());
        assert!(forget(t.path(), "bunicul", "Bucuresci").unwrap());
    }
}

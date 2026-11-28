//! Text clean-up after a handwriting reading, with no model involved: chatter the model wrapped
//! around the transcription, endless repetition, invisible characters, the right comma-below
//! diacritics, names put back to the spelling of the word list, and a rough "does this read like
//! language?" score used to tell whether a page was fed upside down.

/// A letter without case or diacritics, for comparing spellings.
pub fn fold_char(c: char) -> char {
    let c = c.to_lowercase().next().unwrap_or(c);
    match c {
        'ă' | 'â' | 'á' | 'à' | 'ä' | 'ã' | 'å' | 'ā' | 'ą' => 'a',
        'î' | 'í' | 'ì' | 'ï' | 'ī' | 'ı' => 'i',
        'ș' | 'ş' | 'š' | 'ś' => 's',
        'ț' | 'ţ' | 'ť' => 't',
        'é' | 'è' | 'ê' | 'ë' | 'ē' | 'ę' | 'ě' => 'e',
        'ó' | 'ò' | 'ô' | 'ö' | 'õ' | 'ő' | 'ø' | 'ō' => 'o',
        'ú' | 'ù' | 'û' | 'ü' | 'ű' | 'ū' | 'ů' => 'u',
        'ç' | 'ć' | 'č' => 'c',
        'ñ' | 'ń' | 'ň' => 'n',
        'ž' | 'ź' | 'ż' => 'z',
        'ý' | 'ÿ' => 'y',
        'ł' => 'l',
        'ř' => 'r',
        'ď' | 'đ' => 'd',
        c => c,
    }
}

fn folded(s: &str) -> Vec<char> {
    s.chars().map(fold_char).collect()
}

/// Is the edit distance between two words at most 1 (one letter changed, added or missing)?
fn within_one(a: &[char], b: &[char]) -> bool {
    let (la, lb) = (a.len(), b.len());
    if la.abs_diff(lb) > 1 {
        return false;
    }
    let (mut i, mut j, mut diff) = (0, 0, 0);
    while i < la && j < lb {
        if a[i] == b[j] {
            i += 1;
            j += 1;
            continue;
        }
        diff += 1;
        if diff > 1 {
            return false;
        }
        if la > lb {
            i += 1;
        } else if lb > la {
            j += 1;
        } else {
            i += 1;
            j += 1;
        }
    }
    diff + (la - i) + (lb - j) <= 1
}

/// The spelling of a list entry in the case of the word it replaces.
fn recase(entry: &str, tok: &str) -> String {
    let letters: Vec<char> = tok.chars().filter(|c| c.is_alphabetic()).collect();
    if letters.len() >= 2 && letters.iter().all(|c| c.is_uppercase()) {
        return entry.to_uppercase();
    }
    let first_up = tok.chars().next().is_some_and(char::is_uppercase);
    let mut it = entry.chars();
    match it.next() {
        Some(f) if first_up => f.to_uppercase().chain(it).collect(),
        Some(f) => f.to_lowercase().chain(it).collect(),
        None => String::new(),
    }
}

/// Put the names of the word list back into the text where the reading wrote them without the right
/// diacritics or case ("Brasov" → "Brașov"), or one letter off ("Brasou", only for capitalised
/// words of six letters or more, and only when exactly one entry is that close). Text inside
/// `[crossed out: …]` is left alone.
pub fn snap_words(text: &str, words: &[String]) -> String {
    let mut entries: Vec<(Vec<char>, String)> = vec![];
    for w in words {
        for t in w
            .split(|c: char| !c.is_alphabetic())
            .filter(|t| t.chars().count() >= 4)
        {
            if !entries.iter().any(|(_, s)| s == t) {
                entries.push((folded(t), t.to_string()));
            }
        }
    }
    if entries.is_empty() {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '[' && chars[i..].iter().take(14).collect::<String>() == "[crossed out: " {
            let end = chars[i..]
                .iter()
                .position(|&c| c == ']')
                .map_or(chars.len(), |p| i + p + 1);
            out.extend(&chars[i..end]);
            i = end;
        } else if chars[i].is_alphabetic() {
            let mut j = i;
            while j < chars.len() && chars[j].is_alphabetic() {
                j += 1;
            }
            let tok: String = chars[i..j].iter().collect();
            out.push_str(&snap_one(&tok, &entries));
            i = j;
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out
}

fn snap_one(tok: &str, entries: &[(Vec<char>, String)]) -> String {
    let n = tok.chars().count();
    if n < 4 || entries.iter().any(|(_, s)| s == tok) {
        return tok.to_string();
    }
    let f = folded(tok);
    if let Some((_, s)) = entries.iter().find(|(g, _)| *g == f) {
        return recase(s, tok);
    }
    let capital = tok.chars().next().is_some_and(char::is_uppercase);
    if capital && n >= 6 {
        let near: Vec<&(Vec<char>, String)> = entries
            .iter()
            .filter(|(g, _)| g.len() >= 6 && within_one(g, &f))
            .collect();
        if near.len() == 1 {
            return recase(&near[0].1, tok);
        }
    }
    tok.to_string()
}

fn mentions(lang: &str, any: &[&str]) -> bool {
    let l = lang.to_lowercase();
    any.iter().any(|a| l.contains(a))
}

/// Invisible characters out, comma-below Romanian letters (never the cedilla forms) and double-acute
/// Hungarian ones, no trailing spaces, at most one blank line in a row.
pub fn normalize(text: &str, lang: &str) -> String {
    let mut t: String = text
        .chars()
        .filter(|c| {
            !matches!(
                c,
                '\u{200b}' | '\u{200c}' | '\u{200d}' | '\u{feff}' | '\u{2060}' | '\u{00ad}' | '\r'
            )
        })
        .map(|c| {
            if c == '\u{a0}' || c == '\u{202f}' {
                ' '
            } else {
                c
            }
        })
        .collect();
    if mentions(lang, &["roman", "român", "moldov"]) {
        for (a, b) in [
            ("s\u{327}", "ș"),
            ("S\u{327}", "Ș"),
            ("t\u{327}", "ț"),
            ("T\u{327}", "Ț"),
            ("s\u{326}", "ș"),
            ("S\u{326}", "Ș"),
            ("t\u{326}", "ț"),
            ("T\u{326}", "Ț"),
            ("ş", "ș"),
            ("Ş", "Ș"),
            ("ţ", "ț"),
            ("Ţ", "Ț"),
        ] {
            t = t.replace(a, b);
        }
    }
    if mentions(lang, &["hungar", "magyar", "maghiar"]) {
        for (a, b) in [("õ", "ő"), ("û", "ű"), ("Õ", "Ő"), ("Û", "Ű")] {
            t = t.replace(a, b);
        }
    }
    let mut out: Vec<&str> = vec![];
    let mut blank = false;
    for l in t.lines() {
        let l = l.trim_end();
        if l.is_empty() {
            if !blank && !out.is_empty() {
                out.push("");
            }
            blank = true;
        } else {
            out.push(l);
            blank = false;
        }
    }
    while out.last().is_some_and(|l| l.is_empty()) {
        out.pop();
    }
    out.join("\n")
}

/// Lines that repeat over and over (a model stuck in a loop) are cut to two copies; so are runs of
/// the same one to four words repeated six times or more in a line.
pub fn collapse_loops(text: &str) -> String {
    let key = |l: &str| -> String {
        l.chars()
            .filter(|c| c.is_alphanumeric())
            .flat_map(char::to_lowercase)
            .collect()
    };
    let mut out: Vec<String> = vec![];
    let mut run = 0usize;
    let mut prev = String::new();
    for l in text.lines() {
        let k = key(l);
        if k.chars().count() >= 6 && k == prev {
            run += 1;
            if run >= 2 {
                continue;
            }
        } else {
            run = 0;
        }
        prev = k;
        out.push(collapse_words(l));
    }
    out.join("\n")
}

fn collapse_words(line: &str) -> String {
    let toks: Vec<&str> = line.split_whitespace().collect();
    if toks.len() < 12 {
        return line.to_string();
    }
    let mut out: Vec<&str> = vec![];
    let mut i = 0;
    'outer: while i < toks.len() {
        for k in 1..=4usize {
            if i + k > toks.len() {
                break;
            }
            let mut reps = 1;
            while i + (reps + 1) * k <= toks.len()
                && toks[i + reps * k..i + (reps + 1) * k] == toks[i..i + k]
            {
                reps += 1;
            }
            if reps >= 6 {
                out.extend(&toks[i..i + 2 * k]);
                i += reps * k;
                continue 'outer;
            }
        }
        out.push(toks[i]);
        i += 1;
    }
    out.join(" ")
}

/// Take away what a chatty model writes around a transcription: an opening line such as "Here is the
/// transcription:" and a closing note.
pub fn strip_chatter(text: &str) -> String {
    let plain = |l: &str| l.trim().trim_matches('*').trim().to_lowercase();
    let lines: Vec<&str> = text.lines().collect();
    let (mut a, mut b) = (0usize, lines.len());
    const OPEN: [&str; 9] = [
        "here is",
        "here's",
        "here are",
        "sure",
        "certainly",
        "below is",
        "the transcription",
        "transcription",
        "okay",
    ];
    while a + 1 < b {
        let l = plain(lines[a]);
        if l.is_empty()
            || (l.ends_with(':')
                && l.chars().count() <= 120
                && OPEN.iter().any(|p| l.starts_with(p)))
        {
            a += 1;
        } else {
            break;
        }
    }
    const CLOSE: [&str; 7] = [
        "note:",
        "notes:",
        "(note",
        "i hope",
        "let me know",
        "end of transcription",
        "transcription complete",
    ];
    while b > a + 1 {
        let l = plain(lines[b - 1]);
        if l.is_empty() || CLOSE.iter().any(|p| l.starts_with(p)) {
            b -= 1;
        } else {
            break;
        }
    }
    lines[a..b].join("\n")
}

fn is_vowel(c: char) -> bool {
    matches!(fold_char(c), 'a' | 'e' | 'i' | 'o' | 'u' | 'y')
}

/// How much the text reads like language, from 0 (garbage, nothing, only "[illegible]") to 1.
/// Upside-down or sideways writing comes back from a model as strings with no vowels, runs of
/// consonants and many unreadable words. A few real letters and no complaints count as fine.
pub fn sense_score(text: &str) -> f64 {
    let unclear = text.matches("[illegible").count() + text.matches("[?").count();
    let text = &text.replace("[illegible]", " ").replace("[no text]", " ");
    let mut words = 0usize;
    let mut good = 0usize;
    let mut letters = 0usize;
    for tok in text.split(|c: char| !c.is_alphabetic()) {
        let n = tok.chars().count();
        letters += n;
        if n < 3 {
            continue;
        }
        words += 1;
        let (mut run, mut worst) = (0usize, 0usize);
        for c in tok.chars() {
            if is_vowel(c) {
                run = 0;
            } else {
                run += 1;
                worst = worst.max(run);
            }
        }
        if tok.chars().any(is_vowel) && worst <= 4 {
            good += 1;
        }
    }
    if letters < 6 || words == 0 {
        return if unclear > 0 || text.trim().is_empty() {
            0.0
        } else {
            0.75
        };
    }
    let share = good as f64 / words as f64;
    let penalty = (unclear as f64 / (words as f64 + 1.0) * 1.5).min(0.6);
    (share - penalty).clamp(0.0, 1.0)
}

/// All of the above in the right order, for a finished reading.
pub fn polish(text: &str, lang: &str, words: &[String]) -> String {
    let t = strip_chatter(text);
    let t = normalize(&t, lang);
    let t = collapse_loops(&t);
    snap_words(&t, words)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn names_get_their_diacritics_and_case_back() {
        let list = w(&["Brașov", "Gheorghe Șincai"]);
        assert_eq!(
            snap_words("Am ajuns la Brasov.", &list),
            "Am ajuns la Brașov."
        );
        assert_eq!(snap_words("BRASOV, 3 mai", &list), "BRAȘOV, 3 mai");
        assert_eq!(snap_words("către Sincai", &list), "către Șincai");
        // one letter off, capitalised, and only one entry that close
        assert_eq!(
            snap_words("Am trecut prin Brasou.", &list),
            "Am trecut prin Brașov."
        );
        // an ordinary word is not turned into a name, a correct spelling and crossed-out text stay
        assert_eq!(snap_words("brașoave", &list), "brașoave");
        assert_eq!(snap_words("Brașov", &list), "Brașov");
        assert_eq!(
            snap_words("[crossed out: Brasov] Brașov", &list),
            "[crossed out: Brasov] Brașov"
        );
        assert_eq!(snap_words("nimic", &[]), "nimic");
    }

    #[test]
    fn a_word_list_with_two_close_names_does_not_guess() {
        let list = w(&["Marian", "Mariana"]);
        assert_eq!(snap_words("Mariano", &list), "Mariano");
    }

    #[test]
    fn romanian_gets_comma_below_and_hungarian_double_acutes() {
        assert_eq!(
            normalize("Bra\u{15f}ov \u{163}ar\u{103}", "Romanian"),
            "Brașov țară"
        );
        assert_eq!(
            normalize("sa\u{327} ta\u{327}", "Romanian"),
            "sa\u{327} ta\u{327}"
                .replace("s\u{327}", "ș")
                .replace("t\u{327}", "ț")
        );
        assert_eq!(normalize("kõ űr", "Hungarian"), "kő űr");
        // other languages keep their own letters
        assert_eq!(normalize("Ça\u{15f}", "Turkish"), "Ça\u{15f}");
    }

    #[test]
    fn invisible_characters_and_blank_runs_go() {
        let t = normalize("a\u{200b}b  \r\n\n\n\nc\u{a0}d\n\n", "English");
        assert_eq!(t, "ab\n\nc d");
    }

    #[test]
    fn loops_are_cut() {
        let looped = format!(
            "Dragă Ana,\n{}\nSfârșit",
            "Te iubesc mult.\n".repeat(30).trim_end()
        );
        let c = collapse_loops(&looped);
        assert_eq!(c.matches("Te iubesc mult.").count(), 2, "{c}");
        assert!(c.starts_with("Dragă Ana,") && c.ends_with("Sfârșit"));
        let words = format!("Am zis {} și gata cu totul azi mâine", "da ".repeat(20));
        let c = collapse_loops(&words);
        assert_eq!(c.matches("da").count(), 2, "{c}");
        // honest repetition is kept
        assert_eq!(
            collapse_loops("ha ha ha\nnu\nnu\nnu"),
            "ha ha ha\nnu\nnu\nnu"
        );
    }

    #[test]
    fn a_chatty_model_is_stripped_to_the_transcription() {
        let t = strip_chatter(
            "Here is the transcription:\n\nDragă Ana,\nam sosit.\n\nNote: some words were unclear.",
        );
        assert_eq!(t, "Dragă Ana,\nam sosit.");
        assert_eq!(strip_chatter("**Transcription:**\nDragă Ana"), "Dragă Ana");
        // a letter that merely starts like that is kept
        assert_eq!(
            strip_chatter("Sure, dragă Ana,\nam sosit."),
            "Sure, dragă Ana,\nam sosit."
        );
        // never strips everything
        assert_eq!(strip_chatter("Here is it:"), "Here is it:");
    }

    #[test]
    fn language_scores_high_and_garbage_scores_low() {
        let good =
            sense_score("Dragă Ana, am sosit la Brașov pe 3 mai și drumul a fost foarte lung.");
        let bad = sense_score("nxkp wrtz bcdf qwrt [illegible] plkm [illegible] vbnm");
        assert!(good > 0.8, "{good}");
        assert!(bad < 0.35, "{bad}");
        assert_eq!(sense_score(""), 0.0);
        assert_eq!(sense_score("[illegible]"), 0.0);
        assert_eq!(sense_score("Ok, Ana"), 0.75);
        assert!(sense_score("[no text]") <= 0.75);
    }

    #[test]
    fn polish_runs_everything_in_order() {
        let t = polish(
            "Here's the transcription:\n\nAm ajuns la Brasov,  \n\n\n\ncu \u{15f}i Ana.\n",
            "Romanian",
            &w(&["Brașov"]),
        );
        assert_eq!(t, "Am ajuns la Brașov,\n\ncu și Ana.");
    }
}

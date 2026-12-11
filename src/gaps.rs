//! What is missing from the library, found without any model: documents that are mentioned but
//! absent, holes in numbered series, and months with nothing in an otherwise steady flow.
use crate::library::{Doc, fold};
use regex::Regex;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct MissingRef {
    /// the reference as written, e.g. "Annex 3" or "nr. 412/2025"
    pub reference: String,
    pub mentioned_in: Vec<String>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct SeriesGap {
    /// the common start of the names, e.g. "invoice-"
    pub series: String,
    pub have: usize,
    pub first: u64,
    pub last: u64,
    pub missing: Vec<u64>,
}

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Gaps {
    pub missing_refs: Vec<MissingRef>,
    pub series: Vec<SeriesGap>,
    /// "YYYY-MM" months with no document between months that have some
    pub quiet_months: Vec<String>,
}

fn base(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

fn stem(path: &str) -> String {
    let b = base(path);
    // "letter.ocr.txt" and "letter.txt" are the same document for a series
    let b = b.split('.').next().unwrap_or(b);
    fold(b)
}

/// "Annex 3", "anexa nr. 2", "Appendix IV", "Anlage 5" …, normalised to `annex <n>`.
fn annex_refs(text: &str) -> BTreeMap<String, String> {
    let re = Regex::new(
        r"(?i)\b(anex[aăei]|annex|annexe|appendix|anlage|allegato|anexo|melléklet)\s+(?:nr\.?\s*|no\.?\s*)?(\d{1,3}|[IVX]{1,5})\b",
    )
    .unwrap();
    let mut out = BTreeMap::new();
    for c in re.captures_iter(text) {
        let n = c[2].to_uppercase();
        out.entry(format!("annex {n}"))
            .or_insert_with(|| c[0].split_whitespace().collect::<Vec<_>>().join(" "));
    }
    out
}

/// Registered numbers: "nr. 412/2025", "No. 1234/12.03.2024".
fn number_refs(text: &str) -> BTreeSet<String> {
    let re =
        Regex::new(r"(?i)\b(?:nr|no)\.?\s*(\d{2,7})\s*/\s*(\d{2}\.\d{2}\.\d{4}|\d{4})\b").unwrap();
    re.captures_iter(text)
        .map(|c| format!("{}/{}", &c[1], &c[2]))
        .collect()
}

/// A document "is" a reference when its name or its very first words carry it ("ANEXA NR. 2",
/// "Nr. 77/2025"); a mention further down is a mention.
fn head(text: &str) -> String {
    fold(&text.trim_start().chars().take(30).collect::<String>())
}

pub fn missing_refs(docs: &[(String, String)]) -> Vec<MissingRef> {
    let heads: Vec<(String, String)> = docs.iter().map(|(p, t)| (fold(base(p)), head(t))).collect();
    let mut found: BTreeMap<String, (String, BTreeSet<String>)> = BTreeMap::new();
    for (path, text) in docs {
        for (key, shown) in annex_refs(text) {
            let n = fold(key.trim_start_matches("annex "));
            let word = Regex::new(&format!(
                r"(anex[aei]?|annexe?|appendix|anlage|allegato|anexo|melleklet)[\s_\-]*(nr\.?\s*|no\.?\s*)?{}\b",
                regex::escape(&n)
            ))
            .unwrap();
            // present when a document is named so or opens with it (this one included: a document
            // that opens with "Annex 3" is that annex, not a mention of a missing one)
            let here = heads
                .iter()
                .any(|(name, h)| word.is_match(name) || word.is_match(h));
            if !here {
                let e = found.entry(key).or_insert((shown, BTreeSet::new()));
                e.1.insert(path.clone());
            }
        }
        for num in number_refs(text) {
            let needle = fold(&num);
            let lead = needle.split('/').next().unwrap_or("").to_string();
            let own = Regex::new(&format!(r"(^|\D){}(\D|$)", regex::escape(&lead))).unwrap();
            let here = heads
                .iter()
                .any(|(name, h)| own.is_match(name) || h.replace(' ', "").contains(&needle));
            if !here {
                let e = found
                    .entry(format!("nr {num}"))
                    .or_insert((format!("nr. {num}"), BTreeSet::new()));
                e.1.insert(path.clone());
            }
        }
    }
    found
        .into_values()
        .map(|(reference, in_)| MissingRef {
            reference,
            mentioned_in: in_.into_iter().collect(),
        })
        .collect()
}

/// Holes in numbered file names: invoice-101, invoice-102, invoice-104 → 103 is missing.
pub fn series_gaps(paths: &[String]) -> Vec<SeriesGap> {
    let re = Regex::new(r"^(.*?)(\d{1,9})$").unwrap();
    let mut groups: BTreeMap<(String, usize), BTreeSet<u64>> = BTreeMap::new();
    for p in paths {
        let s = stem(p);
        if let Some(c) = re.captures(&s)
            && let Ok(n) = c[2].parse::<u64>()
        {
            // a bare year or date is not a series number
            if c[1].trim_end_matches(['-', '_', ' ']).is_empty() {
                continue;
            }
            groups
                .entry((c[1].to_string(), c[2].len()))
                .or_default()
                .insert(n);
        }
    }
    let mut out = vec![];
    for ((prefix, _), nums) in groups {
        if nums.len() < 3 {
            continue;
        }
        let (first, last) = (*nums.first().unwrap(), *nums.last().unwrap());
        let span = last - first + 1;
        // a real series is dense: at least half of the range is there
        if span as usize > nums.len() * 2 {
            continue;
        }
        let missing: Vec<u64> = (first..=last)
            .filter(|n| !nums.contains(n))
            .take(50)
            .collect();
        if !missing.is_empty() {
            out.push(SeriesGap {
                series: prefix,
                have: nums.len(),
                first,
                last,
                missing,
            });
        }
    }
    out
}

/// (year, month) of a Unix time in UTC.
pub fn year_month(secs: i64) -> (i64, u32) {
    let z = secs.div_euclid(86_400) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + (m <= 2) as i64, m)
}

/// Months without a single document, when the library otherwise has something almost every month.
pub fn quiet_months(mtimes: &[i64]) -> Vec<String> {
    let months: BTreeSet<(i64, u32)> = mtimes
        .iter()
        .filter(|t| **t > 0)
        .map(|t| year_month(*t))
        .collect();
    if months.len() < 6 {
        return vec![];
    }
    let (first, last) = (*months.first().unwrap(), *months.last().unwrap());
    let mut all = vec![];
    let (mut y, mut m) = first;
    while (y, m) <= last && all.len() < 1200 {
        all.push((y, m));
        m += 1;
        if m > 12 {
            m = 1;
            y += 1;
        }
    }
    // only a steady flow has meaningful holes: at least 3 of every 4 months have documents
    if months.len() * 4 < all.len() * 3 {
        return vec![];
    }
    all.into_iter()
        .filter(|ym| !months.contains(ym))
        .map(|(y, m)| format!("{y:04}-{m:02}"))
        .collect()
}

pub fn gaps(docs: &[Doc], texts: &[(String, String)]) -> Gaps {
    Gaps {
        missing_refs: missing_refs(texts),
        series: series_gaps(&docs.iter().map(|d| d.path.clone()).collect::<Vec<_>>()),
        quiet_months: quiet_months(&docs.iter().map(|d| d.mtime).collect::<Vec<_>>()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(p: &str, t: &str) -> (String, String) {
        (p.to_string(), t.to_string())
    }

    #[test]
    fn an_annex_that_is_mentioned_but_absent_is_reported() {
        let docs = vec![
            d(
                "contract.txt",
                "The prices are listed in Annex 3 and the schedule in Annex 1.",
            ),
            d("annex-1.txt", "Schedule of deliveries."),
        ];
        let m = missing_refs(&docs);
        assert_eq!(m.len(), 1, "{m:?}");
        assert_eq!(m[0].reference, "Annex 3");
        assert_eq!(m[0].mentioned_in, vec!["contract.txt"]);
    }

    #[test]
    fn an_annex_found_by_its_heading_is_not_missing() {
        let docs = vec![
            d(
                "contract.txt",
                "Conform anexei 2, plata se face lunar. Vezi anexa nr. 2.",
            ),
            d("scan0007.txt", "ANEXA NR. 2\nGrafic de plăți"),
        ];
        assert!(missing_refs(&docs).is_empty(), "{:?}", missing_refs(&docs));
    }

    #[test]
    fn a_registered_number_with_no_document_is_reported() {
        let docs = vec![
            d(
                "reply.txt",
                "Ca răspuns la adresa nr. 412/2025, vă comunicăm următoarele.",
            ),
            d("other.txt", "Nr. 77/2025\nNotă internă."),
        ];
        let m = missing_refs(&docs);
        assert_eq!(m.len(), 1, "{m:?}");
        assert_eq!(m[0].reference, "nr. 412/2025");
    }

    #[test]
    fn holes_in_a_numbered_series_are_listed() {
        let p: Vec<String> = [
            "inv-101.pdf",
            "inv-102.pdf",
            "inv-104.pdf",
            "x/inv-105.pdf",
            "2024.txt",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        let g = series_gaps(&p);
        assert_eq!(g.len(), 1);
        assert_eq!(g[0].missing, vec![103]);
        assert_eq!((g[0].first, g[0].last, g[0].have), (101, 105, 4));
    }

    #[test]
    fn scattered_numbers_are_not_a_series() {
        let p: Vec<String> = ["scan-1.pdf", "scan-50.pdf", "scan-900.pdf"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert!(series_gaps(&p).is_empty());
    }

    #[test]
    fn a_month_without_documents_in_a_steady_flow_is_quiet() {
        // 2024-01 .. 2024-08 without 2024-05
        let day = 86_400;
        let jan = 1_704_067_200; // 2024-01-01
        let t: Vec<i64> = [0, 31, 60, 91, 152, 182, 213]
            .iter()
            .map(|d| jan + d * day)
            .collect();
        assert_eq!(year_month(jan), (2024, 1));
        assert_eq!(quiet_months(&t), vec!["2024-05"]);
    }
}

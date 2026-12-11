//! Citations to the millimetre: where on the page a cited passage stands. For a scan or a photo
//! the words' positions come from tesseract; for a PDF with a text layer (a searchable PDF made
//! by CartaColibri or LegatorOCR included) from poppler. The answer is a list of rectangles, one
//! per line of the passage, that the viewer draws over the page.
use crate::library::fold;
use regex::Regex;
use serde::Serialize;
use std::collections::HashMap;
use std::path::Path;

#[derive(Clone, Debug, PartialEq)]
pub struct WordBox {
    pub page: u32,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub text: String,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Region {
    /// 1-based page
    pub page: u32,
    pub page_w: f64,
    pub page_h: f64,
    /// one rectangle per line of the passage, in page units
    pub rects: Vec<Rect>,
    /// share (0..1) of the passage's words found in that place
    pub matched: f64,
}

/// (page sizes by page number, words) from tesseract's TSV output.
pub fn words_from_tsv(tsv: &str) -> (HashMap<u32, (f64, f64)>, Vec<WordBox>) {
    let (mut pages, mut words) = (HashMap::new(), vec![]);
    for line in tsv.lines().skip(1) {
        let c: Vec<&str> = line.splitn(12, '\t').collect();
        if c.len() < 12 {
            continue;
        }
        let n = |i: usize| c[i].trim().parse::<f64>().unwrap_or(0.0);
        let page = c[1].trim().parse::<u32>().unwrap_or(1).max(1);
        match c[0].trim() {
            "1" => {
                pages.insert(page, (n(8), n(9)));
            }
            "5" if !c[11].trim().is_empty() => words.push(WordBox {
                page,
                x: n(6),
                y: n(7),
                w: n(8),
                h: n(9),
                text: c[11].trim().to_string(),
            }),
            _ => {}
        }
    }
    (pages, words)
}

fn unescape(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

/// (page sizes, words) from `pdftotext -bbox` XHTML.
pub fn words_from_bbox(xhtml: &str) -> (HashMap<u32, (f64, f64)>, Vec<WordBox>) {
    let page_re = Regex::new(r#"<page width="([\d.]+)" height="([\d.]+)""#).unwrap();
    let word_re = Regex::new(
        r#"<word xMin="([\d.\-]+)" yMin="([\d.\-]+)" xMax="([\d.\-]+)" yMax="([\d.\-]+)">([^<]*)</word>"#,
    )
    .unwrap();
    let (mut pages, mut words) = (HashMap::new(), vec![]);
    let mut page = 0u32;
    for line in xhtml.lines() {
        if let Some(c) = page_re.captures(line) {
            page += 1;
            pages.insert(
                page,
                (c[1].parse().unwrap_or(0.0), c[2].parse().unwrap_or(0.0)),
            );
        }
        for c in word_re.captures_iter(line) {
            let f = |i: usize| c[i].parse::<f64>().unwrap_or(0.0);
            let text = unescape(c[5].trim());
            if page > 0 && !text.is_empty() {
                words.push(WordBox {
                    page,
                    x: f(1),
                    y: f(2),
                    w: (f(3) - f(1)).max(0.0),
                    h: (f(4) - f(2)).max(0.0),
                    text,
                });
            }
        }
    }
    (pages, words)
}

fn tokens(s: &str) -> Vec<String> {
    fold(s)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(String::from)
        .collect()
}

/// The stretch of the page whose words best match the passage: a window as long as the passage
/// slides over the words of each page; the place with most words in common wins. None when less
/// than 6 in 10 of the passage's words are there.
pub fn find_region(
    pages: &HashMap<u32, (f64, f64)>,
    words: &[WordBox],
    passage: &str,
) -> Option<Region> {
    let want = tokens(passage);
    if want.is_empty() || words.is_empty() {
        return None;
    }
    let want: Vec<String> = want.into_iter().take(120).collect();
    let mut need: HashMap<&str, i32> = HashMap::new();
    for w in &want {
        *need.entry(w.as_str()).or_default() += 1;
    }
    // one token per word box (a box like "thirty-day" still counts through its first token)
    let toks: Vec<String> = words
        .iter()
        .map(|w| tokens(&w.text).into_iter().next().unwrap_or_default())
        .collect();
    let n = want.len();
    let mut best: Option<(usize, usize, usize)> = None; // (matched, start, end)
    let mut start = 0;
    while start < words.len() {
        let page = words[start].page;
        let end = start + words[start..].iter().take_while(|w| w.page == page).count();
        let mut have: HashMap<&str, i32> = HashMap::new();
        let mut matched = 0usize;
        for i in start..end {
            let t = toks[i].as_str();
            let e = have.entry(t).or_default();
            *e += 1;
            if *e <= need.get(t).copied().unwrap_or(0) {
                matched += 1;
            }
            if i >= start + n {
                let out = toks[i - n].as_str();
                let e = have.entry(out).or_default();
                if *e <= need.get(out).copied().unwrap_or(0) {
                    matched -= 1;
                }
                *e -= 1;
            }
            if best.is_none_or(|b| matched > b.0) {
                best = Some((matched, (i + 1).saturating_sub(n).max(start), i + 1));
            }
        }
        start = end;
    }
    let (matched, a, b) = best?;
    let share = matched as f64 / n as f64;
    if share < 0.6 {
        return None;
    }
    // keep the boxes of the window that belong to the passage, then one rectangle per line
    let mut left = need.clone();
    let mut boxes: Vec<&WordBox> = vec![];
    for i in a..b {
        if let Some(c) = left.get_mut(toks[i].as_str())
            && *c > 0
        {
            *c -= 1;
            boxes.push(&words[i]);
        }
    }
    let first = boxes.first()?;
    let page = first.page;
    let mut rects: Vec<Rect> = vec![];
    for w in boxes {
        match rects.last_mut() {
            // same line: the box starts within the height of the current line
            Some(r) if (w.y - r.y).abs() < r.h.max(w.h) * 0.6 && w.x >= r.x => {
                let right = (r.x + r.w).max(w.x + w.w);
                let bottom = (r.y + r.h).max(w.y + w.h);
                r.y = r.y.min(w.y);
                r.w = right - r.x;
                r.h = bottom - r.y;
            }
            _ => rects.push(Rect {
                x: w.x,
                y: w.y,
                w: w.w,
                h: w.h,
            }),
        }
    }
    let (page_w, page_h) = pages.get(&page).copied().unwrap_or((0.0, 0.0));
    Some(Region {
        page,
        page_w,
        page_h,
        rects,
        matched: (share * 100.0).round() / 100.0,
    })
}

pub const IMAGE_EXT: &[&str] = &["png", "jpg", "jpeg", "tif", "tiff", "bmp", "webp", "gif"];

/// Where `passage` stands in the file. For a picture with a searchable PDF beside it
/// (`name.ocr.pdf`), the picture itself is still used, so the rectangles fit the picture.
pub fn locate(path: &Path, passage: &str) -> Result<Region, String> {
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let (pages, words) = if ext == "pdf" {
        words_from_bbox(&crate::extract::pdf_bbox(path)?)
    } else if IMAGE_EXT.contains(&ext.as_str()) {
        words_from_tsv(&crate::extract::ocr_tsv(path)?)
    } else {
        return Err("the place of a passage can be shown for pictures and PDF files".into());
    };
    if words.is_empty() {
        return Err(
            "no words with positions were found in this file (a PDF without a text layer?)".into(),
        );
    }
    find_region(&pages, &words, passage)
        .ok_or_else(|| "the passage was not found on the page".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const TSV: &str = "level\tpage_num\tblock_num\tpar_num\tline_num\tword_num\tleft\ttop\twidth\theight\tconf\ttext\n\
1\t1\t0\t0\t0\t0\t0\t0\t1000\t800\t-1\t\n\
5\t1\t1\t1\t1\t1\t100\t50\t60\t20\t96\tDear\n\
5\t1\t1\t1\t1\t2\t170\t50\t50\t20\t96\tAna,\n\
5\t1\t1\t1\t2\t1\t100\t100\t40\t20\t95\tThe\n\
5\t1\t1\t1\t2\t2\t150\t101\t90\t20\t95\tpayment\n\
5\t1\t1\t1\t2\t3\t250\t100\t60\t20\t95\tterms\n\
5\t1\t1\t1\t3\t1\t100\t140\t40\t20\t95\tare\n\
5\t1\t1\t1\t3\t2\t150\t140\t70\t20\t95\tthirty\n\
5\t1\t1\t1\t3\t3\t230\t140\t50\t20\t95\tdays.\n";

    #[test]
    fn a_passage_is_found_as_one_rectangle_per_line() {
        let (pages, words) = words_from_tsv(TSV);
        assert_eq!(pages[&1], (1000.0, 800.0));
        assert_eq!(words.len(), 8);
        let r = find_region(&pages, &words, "payment terms are thirty days").unwrap();
        assert_eq!(r.page, 1);
        assert_eq!(r.matched, 1.0);
        assert_eq!(r.rects.len(), 2, "{:?}", r.rects);
        assert_eq!(
            r.rects[0],
            Rect {
                x: 150.0,
                y: 100.0,
                w: 160.0,
                h: 21.0
            }
        );
        assert_eq!(r.rects[1].x, 100.0);
        assert_eq!(r.rects[1].w, 180.0);
    }

    #[test]
    fn a_passage_that_is_not_there_gives_nothing() {
        let (pages, words) = words_from_tsv(TSV);
        assert!(find_region(&pages, &words, "the supplier delivers the goods").is_none());
    }

    #[test]
    fn pdf_word_positions_are_read_per_page() {
        let x = "<page width=\"595.0\" height=\"842.0\">\n<word xMin=\"72.0\" yMin=\"80.0\" xMax=\"110.0\" yMax=\"92.0\">Annex</word>\n<word xMin=\"115.0\" yMin=\"80.0\" xMax=\"121.0\" yMax=\"92.0\">3</word>\n</page>\n<page width=\"595.0\" height=\"842.0\">\n<word xMin=\"72.0\" yMin=\"80.0\" xMax=\"130.0\" yMax=\"92.0\">Prices &amp; terms</word>\n</page>";
        let (pages, words) = words_from_bbox(x);
        assert_eq!(pages.len(), 2);
        assert_eq!(words[2].page, 2);
        assert_eq!(words[2].text, "Prices & terms");
        let r = find_region(&pages, &words, "annex 3").unwrap();
        assert_eq!((r.page, r.rects.len()), (1, 1));
    }
}

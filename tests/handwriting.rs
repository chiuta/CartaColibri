//! Handwritten letters: a photo is prepared, cut into strips, read twice by a (fake) engine that can see
//! pictures, the readings are reconciled, the text is indexed, and the `letters` task keeps only events.

use cartacolibri::carta::{self, Backend, Options};
use cartacolibri::handwriting::{self, Config, Quality};
use cartacolibri::library::Library;
use serde_json::Value;
use std::io::Cursor;
use std::sync::{Arc, Mutex};

const LETTER: &str = "Dragă Ana,\nTe îmbrățișez cu drag și sper că ești sănătoasă.\nAm sosit la Brașov pe 3 mai 1912, după o călătorie lungă.\nMâine ne întâlnim cu notarul pentru a semna actul.\nCu drag, Ion";

type Reply = Box<dyn Fn(&Value) -> String + Send>;

/// An engine that lists `models`, answers every chat with `reply(body)` and keeps every chat body.
fn engine(models: &'static [&'static str], reply: Reply) -> (String, Arc<Mutex<Vec<Value>>>) {
    let srv = tiny_http::Server::http("127.0.0.1:0").unwrap();
    let url = format!(
        "http://127.0.0.1:{}",
        srv.server_addr().to_ip().unwrap().port()
    );
    let seen = Arc::new(Mutex::new(Vec::new()));
    let s2 = seen.clone();
    std::thread::spawn(move || {
        for mut rq in srv.incoming_requests() {
            let mut body = String::new();
            let _ = rq.as_reader().read_to_string(&mut body);
            let out = if rq.url().ends_with("/models") {
                serde_json::json!({"data": models.iter().map(|m| serde_json::json!({"id": m})).collect::<Vec<_>>()}).to_string()
            } else {
                let v: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
                let text = reply(&v);
                s2.lock().unwrap().push(v);
                if text == "__FAIL__" {
                    let _ =
                        rq.respond(tiny_http::Response::from_string("boom").with_status_code(500));
                    continue;
                }
                serde_json::json!({"choices":[{"message":{"content": text}}]}).to_string()
            };
            let _ = rq.respond(
                tiny_http::Response::from_string(out).with_header(
                    "Content-Type: application/json"
                        .parse::<tiny_http::Header>()
                        .unwrap(),
                ),
            );
        }
    });
    (url, seen)
}

fn fenced_letter() -> Reply {
    Box::new(|_| format!("```\n{LETTER}\n```"))
}

/// The data-URL prefix of the picture in a chat body (`data:image/png`), or `None` for a text-only chat.
fn picture_kind(v: &Value) -> Option<String> {
    v["messages"][1]["content"]
        .as_array()?
        .iter()
        .find_map(|p| p["image_url"]["url"].as_str())
        .map(|u| u.split(';').next().unwrap_or("").to_string())
}

fn prompt_of(v: &Value) -> String {
    match &v["messages"][1]["content"] {
        Value::Array(a) => a[0]["text"].as_str().unwrap_or("").to_string(),
        Value::String(s) => s.clone(),
        _ => String::new(),
    }
}

fn page_png(dir: &std::path::Path, w: u32, h: u32) -> std::path::PathBuf {
    let p = dir.join("scrisoare.png");
    let mut b = Vec::new();
    image::DynamicImage::ImageLuma8(image::GrayImage::from_fn(w, h, |x, y| {
        image::Luma([if y % 50 == 0 && x >= 20 && x < w - 20 {
            40
        } else {
            210
        }])
    }))
    .write_to(&mut Cursor::new(&mut b), image::ImageFormat::Png)
    .unwrap();
    std::fs::write(&p, b).unwrap();
    p
}

fn cfg(cache: Option<std::path::PathBuf>, quality: Quality) -> Config {
    Config {
        quality,
        lang: "Romanian".into(),
        words: vec![],
        side: 2000,
        cache,
    }
}

#[test]
fn an_undecodable_photo_is_still_sent_as_it_is() {
    let (url, seen) = engine(&["vision-test"], fenced_letter());
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("scrisoare.jpg");
    std::fs::write(&p, [0xff, 0xd8, 0xff, 0xe0, 1, 2, 3]).unwrap();
    let t =
        handwriting::transcribe_cfg(&Backend::gateway(&url, None), &p, &cfg(None, Quality::Best))
            .unwrap();
    assert!(
        t.text.starts_with("Dragă Ana") && !t.text.contains("```"),
        "{}",
        t.text
    );
    assert_eq!(t.calls, 1, "one call: nothing to prepare or compare");
    let sent = seen.lock().unwrap()[0].to_string();
    assert!(sent.contains("data:image/jpeg;base64,/9j/4A"), "{sent}");
    assert!(
        sent.contains("[illegible]") && sent.contains("Never invent"),
        "the prompt asks not to guess: {sent}"
    );
}

#[test]
fn formats_nobody_can_read_are_refused_with_a_reason() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("scan.tif");
    std::fs::write(&p, b"II*\0").unwrap();
    let e =
        handwriting::transcribe_cfg(&Backend::mock(), &p, &cfg(None, Quality::Best)).unwrap_err();
    assert!(
        e.contains("cannot read this picture") && e.contains("TIFF"),
        "{e}"
    );
}

#[test]
fn a_tall_page_is_cut_in_strips_read_twice_and_reconciled() {
    let (url, seen) = engine(
        &["nomic-embed-text", "llama3.1:8b", "qwen2.5vl:7b"],
        Box::new(|v| {
            let p = prompt_of(v);
            let strip = p
                .split("strip ")
                .nth(1)
                .and_then(|r| r.split(' ').next())
                .unwrap_or("1")
                .to_string();
            match picture_kind(v).as_deref() {
                Some("data:image/png") => format!("Linia {strip} citita din imaginea imbunatatita"),
                Some(_) => format!("Linia {strip} citita din imaginea simpla"),
                None => {
                    // the comparison: the first reading again, with one doubtful word
                    let r = p.split("<<READING 1>>\n").nth(1).unwrap_or("");
                    format!("{} [?Brașov]", r.split("\n<<END>>").next().unwrap_or(""))
                }
            }
        }),
    );
    let d = tempfile::tempdir().unwrap();
    let p = page_png(d.path(), 1200, 3000);
    let cache = d.path().join("cache");
    let be = Backend::gateway(&url, None);
    let t = handwriting::transcribe_cfg(&be, &p, &cfg(Some(cache.clone()), Quality::Best)).unwrap();
    let all = seen.lock().unwrap().clone();
    let pics: Vec<&Value> = all.iter().filter(|v| picture_kind(v).is_some()).collect();
    let texts: Vec<&Value> = all.iter().filter(|v| picture_kind(v).is_none()).collect();
    let strips = handwriting::strips(1200, 3000).len();
    assert!(strips >= 2, "a 1200x3000 page is cut");
    assert_eq!(
        pics.len(),
        strips * 2,
        "every strip is read from the enhanced and from the plain picture"
    );
    assert_eq!(
        texts.len(),
        strips,
        "one comparison for every strip, never one huge one"
    );
    assert_eq!(t.calls, strips * 2);
    assert!(
        t.text.contains("imaginea imbunatatita") && t.text.ends_with("[?Brașov]"),
        "{}",
        t.text
    );
    assert!(t.text.contains(&format!("Linia {strips} ")), "{}", t.text);
    assert_eq!(t.unclear, strips);
    // the best vision model was chosen, the embedding model never
    assert!(
        pics.iter().all(|v| v["model"] == "qwen2.5vl:7b"),
        "{:?}",
        pics[0]["model"]
    );
    // strips know their place; the comparison sees both readings
    assert!(prompt_of(pics[0]).contains(&format!("strip 1 of {strips}")));
    let cmp = prompt_of(texts[0]);
    assert!(
        cmp.contains("imaginea imbunatatita") && cmp.contains("imaginea simpla"),
        "{cmp}"
    );
    // a second run reads nothing: the reading is kept
    let before = seen.lock().unwrap().len();
    let again = handwriting::transcribe_cfg(&be, &p, &cfg(Some(cache), Quality::Best)).unwrap();
    assert!(again.cached && again.calls == 0 && again.text == t.text);
    assert_eq!(
        seen.lock().unwrap().len(),
        before,
        "the engine was not asked again"
    );
}

#[test]
fn fast_reads_once_and_equal_readings_need_no_comparison() {
    let (url, seen) = engine(&["m"], Box::new(|_| "Aceeasi citire.".into()));
    let d = tempfile::tempdir().unwrap();
    let p = page_png(d.path(), 900, 600);
    let be = Backend::gateway(&url, None);
    let t = handwriting::transcribe_cfg(&be, &p, &cfg(None, Quality::Fast)).unwrap();
    assert_eq!((t.calls, seen.lock().unwrap().len()), (1, 1));
    let t = handwriting::transcribe_cfg(&be, &p, &cfg(None, Quality::Best)).unwrap();
    assert_eq!(t.calls, 2, "two readings");
    assert_eq!(
        seen.lock().unwrap().len(),
        3,
        "and no comparison: they agree"
    );
    assert_eq!(t.text, "Aceeasi citire.");
}

#[test]
fn names_from_the_word_list_reach_the_model() {
    let (url, seen) = engine(&["m"], Box::new(|_| "Text.".into()));
    let d = tempfile::tempdir().unwrap();
    let p = page_png(d.path(), 900, 600);
    let mut c = cfg(None, Quality::Fast);
    c.words = vec!["Kovács Béla".into(), "Sfântu Gheorghe".into()];
    handwriting::transcribe_cfg(&Backend::gateway(&url, None), &p, &c).unwrap();
    let pr = prompt_of(&seen.lock().unwrap()[0]);
    assert!(pr.contains("Kovács Béla; Sfântu Gheorghe"), "{pr}");
}

#[test]
fn a_corrected_word_reaches_the_model_and_the_same_misreading_is_put_right() {
    let (url, seen) = engine(
        &["m"],
        Box::new(|_| "Dragă Marna, am sosit la [?Bucuresci] ieri.".into()),
    );
    let d = tempfile::tempdir().unwrap();
    let home = d.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let p = page_png(d.path(), 900, 600);
    cartacolibri::hands::correct(&home, "bunica", "Marna", "Mama").unwrap();
    cartacolibri::hands::correct(&home, "bunica", "Bucuresci", "București").unwrap();
    cartacolibri::hands::correct(&home, "altcineva", "sosit", "plecat").unwrap();
    cartacolibri::hands::assign(&home, &p.to_string_lossy(), "bunica").unwrap();
    let be = Backend::gateway(&url, None);
    let t = handwriting::transcribe_for_hand(&be, &p, &cfg(None, Quality::Fast), &home).unwrap();
    assert_eq!(t.text, "Dragă Mama, am sosit la [?București] ieri.");
    let pr = prompt_of(&seen.lock().unwrap()[0]);
    assert!(pr.contains("Mama") && pr.contains("București"), "{pr}");
    assert!(
        !pr.contains("plecat"),
        "another writer's corrections stay out: {pr}"
    );
    // a page of a writer without corrections is read as before
    let q = page_png(&home, 900, 600);
    let t = handwriting::transcribe_for_hand(&be, &q, &cfg(None, Quality::Fast), &home).unwrap();
    assert_eq!(t.text, "Dragă Marna, am sosit la [?Bucuresci] ieri.");
}

#[test]
fn letters_in_a_photo_are_indexed_and_summarised_as_events_only() {
    let (url, _) = engine(&["vision-test"], fenced_letter());
    let t = tempfile::tempdir().unwrap();
    let home = t.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    std::fs::write(
        home.join("settings.json"),
        format!(r#"{{"gateway_url":"{url}"}}"#),
    )
    .unwrap();
    let docs = t.path().join("scrisori");
    std::fs::create_dir_all(&docs).unwrap();
    std::fs::write(
        docs.join("scrisoare.jpg"),
        [0xff, 0xd8, 0xff, 0xe0, 1, 2, 3],
    )
    .unwrap();
    handwriting::force(true);
    let mut lib = Library::open(Some(&home.to_string_lossy()), false).unwrap();
    assert!(lib.ocr, "handwriting makes the library read pictures");
    lib.update(Some(&[docs.to_string_lossy().into_owned()]), &mut |_| {})
        .unwrap();
    let hits = lib.search("Brașov", &Default::default()).unwrap();
    assert!(!hits.is_empty(), "the transcription is searchable");
    let docs = lib.documents(None).unwrap();
    let s = carta::run(
        &lib,
        "letters",
        &docs,
        &Backend::mock(),
        &Options::default(),
        &mut |_| {},
    )
    .unwrap();
    assert!(s.contains("3 mai 1912") && s.contains("Brașov"), "{s}");
    assert!(s.contains("notarul"), "tomorrow's meeting is an event: {s}");
    assert!(
        !s.contains("Dragă") && !s.contains("îmbrățișez") && !s.contains("sănătoasă"),
        "{s}"
    );
    assert!(s.contains("[S1]") && s.contains("**Sources**"), "{s}");
}

#[test]
fn a_blank_page_is_refused_without_asking_the_model() {
    let (url, seen) = engine(
        &["m"],
        Box::new(|_| "Un text inventat despre nimic.".into()),
    );
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("alb.png");
    let mut b = Vec::new();
    image::DynamicImage::ImageLuma8(image::GrayImage::from_pixel(800, 600, image::Luma([215])))
        .write_to(&mut Cursor::new(&mut b), image::ImageFormat::Png)
        .unwrap();
    std::fs::write(&p, b).unwrap();
    let e =
        handwriting::transcribe_cfg(&Backend::gateway(&url, None), &p, &cfg(None, Quality::Best))
            .unwrap_err();
    assert!(e.contains("no writing"), "{e}");
    assert!(
        seen.lock().unwrap().is_empty(),
        "a blank page must not invite the model to invent text"
    );
}

#[test]
fn a_model_that_says_there_is_no_text_adds_nothing() {
    let (url, _) = engine(&["m"], Box::new(|_| "[no text]".into()));
    let d = tempfile::tempdir().unwrap();
    let p = page_png(d.path(), 900, 600);
    let e =
        handwriting::transcribe_cfg(&Backend::gateway(&url, None), &p, &cfg(None, Quality::Fast))
            .unwrap_err();
    assert!(e.contains("no text"), "{e}");
}

#[test]
fn a_page_that_failed_halfway_resumes_without_rereading_finished_strips() {
    use std::sync::atomic::{AtomicBool, Ordering};
    let fail = Arc::new(AtomicBool::new(true));
    let f2 = fail.clone();
    let (url, seen) = engine(
        &["m"],
        Box::new(move |v| {
            let p = prompt_of(v);
            if p.contains("strip 2 of") && f2.load(Ordering::Relaxed) {
                "__FAIL__".into()
            } else if let Some(i) = p.find("strip ") {
                format!("Randul din {}", p[i..i + 12].replace(' ', "_"))
            } else {
                "Randul singur".into()
            }
        }),
    );
    let d = tempfile::tempdir().unwrap();
    let p = page_png(d.path(), 1200, 3000);
    let be = Backend::gateway(&url, None);
    let c = cfg(Some(d.path().join("cache")), Quality::Fast);
    let n = handwriting::strips(1200, 3000).len();
    assert!(n >= 3);
    assert!(
        handwriting::transcribe_cfg(&be, &p, &c).is_err(),
        "strip 2 fails"
    );
    let first_run = seen.lock().unwrap().len();
    fail.store(false, Ordering::Relaxed);
    let t = handwriting::transcribe_cfg(&be, &p, &c).unwrap();
    let second_run = seen.lock().unwrap().len() - first_run;
    assert_eq!(second_run, n - 1, "strip 1 was kept from the first run");
    assert_eq!(t.calls, n - 1);
    assert!(
        t.text.contains("strip_1_of") && t.text.contains(&format!("strip_{n}_of")),
        "{}",
        t.text
    );
    // the page is done: no leftovers of the strips
    let left: Vec<_> = std::fs::read_dir(d.path().join("cache"))
        .unwrap()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().ends_with(".part"))
        .collect();
    assert!(left.is_empty(), "{left:?}");
}

#[test]
fn a_comment_instead_of_a_reconciliation_keeps_the_first_reading() {
    let (url, _) = engine(
        &["m"],
        Box::new(|v| match picture_kind(v).as_deref() {
            Some("data:image/png") => {
                "Am sosit la Brașov pe 3 mai 1912 după o călătorie lungă.".into()
            }
            Some(_) => "Am sosit la Brasov pe 8 mai 1912 dupa o calatorie lunga.".into(),
            None => "Iată varianta finală a transcrierii.".into(),
        }),
    );
    let d = tempfile::tempdir().unwrap();
    let p = page_png(d.path(), 900, 600);
    let t =
        handwriting::transcribe_cfg(&Backend::gateway(&url, None), &p, &cfg(None, Quality::Best))
            .unwrap();
    assert!(t.text.contains("3 mai 1912"), "{}", t.text);
}

// ---------------------------------------------------------------- orientation, voting, polishing

fn b64_decode(s: &str) -> Vec<u8> {
    let val = |c: u8| match c {
        b'A'..=b'Z' => Some(c - b'A'),
        b'a'..=b'z' => Some(c - b'a' + 26),
        b'0'..=b'9' => Some(c - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    };
    let (mut out, mut acc, mut bits) = (vec![], 0u32, 0);
    for c in s.bytes().filter_map(val) {
        acc = (acc << 6) | u32::from(c);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    out
}

/// Is the picture in this chat upright? The test pages carry a big black block at the top left.
fn upright(v: &Value) -> bool {
    let url = v["messages"][1]["content"]
        .as_array()
        .and_then(|a| a.iter().find_map(|p| p["image_url"]["url"].as_str()))
        .unwrap_or("");
    let img = image::load_from_memory(&b64_decode(url.split("base64,").nth(1).unwrap_or("")))
        .unwrap()
        .to_luma8();
    let (mut sx, mut sy, mut n) = (0u64, 0u64, 0u64);
    for (x, y, p) in img.enumerate_pixels() {
        if p.0[0] < 100 {
            sx += u64::from(x);
            sy += u64::from(y);
            n += 1;
        }
    }
    n > 0 && sx / n < u64::from(img.width()) / 2 && sy / n < u64::from(img.height()) / 2
}

/// A page with a black block at the top left and lines of dashes, turned `turns` quarter turns clockwise.
fn marked_page(dir: &std::path::Path, turns: u8) -> std::path::PathBuf {
    let (w, h) = (900u32, 600u32);
    let mut g = image::GrayImage::from_pixel(w, h, image::Luma([215]));
    for y in 0..h {
        for x in 0..w {
            if (x < 300 && y < 150) || (y % 50 == 0 && x >= 20 && x < w - 20) {
                g.put_pixel(x, y, image::Luma([30]));
            }
        }
    }
    let mut img = image::DynamicImage::ImageLuma8(g);
    for _ in 0..turns {
        img = img.rotate90();
    }
    let p = dir.join("intoarsa.png");
    let mut b = Vec::new();
    img.write_to(&mut Cursor::new(&mut b), image::ImageFormat::Png)
        .unwrap();
    std::fs::write(&p, b).unwrap();
    p
}

fn upright_engine() -> (String, Arc<Mutex<Vec<Value>>>) {
    engine(
        &["vision-test"],
        Box::new(|v| {
            if upright(v) {
                LETTER.to_string()
            } else {
                "xkrt wqzp [illegible] bnvc [illegible] tzzk".to_string()
            }
        }),
    )
}

#[test]
fn a_page_fed_upside_down_is_turned_and_read() {
    let (url, seen) = upright_engine();
    let d = tempfile::tempdir().unwrap();
    let p = marked_page(d.path(), 2);
    let t = handwriting::transcribe_cfg(
        &Backend::gateway(&url, None),
        &p,
        &cfg(Some(d.path().join("c")), Quality::Best),
    )
    .unwrap();
    assert_eq!(t.text, LETTER);
    // the page as it came (garbage), the turned page (good: used as the first reading), the plain look
    assert_eq!(t.calls, 3, "{:?}", seen.lock().unwrap().len());
    assert_eq!(seen.lock().unwrap().len(), 3);
}

#[test]
fn a_page_photographed_sideways_is_turned_back() {
    let (url, seen) = upright_engine();
    let d = tempfile::tempdir().unwrap();
    // a quarter turn clockwise: the lines now run up and down
    let p = marked_page(d.path(), 1);
    let t =
        handwriting::transcribe_cfg(&Backend::gateway(&url, None), &p, &cfg(None, Quality::Fast))
            .unwrap();
    assert_eq!(t.text, LETTER);
    // as it came, then the wrong turn (clockwise again), then the right one
    assert_eq!(seen.lock().unwrap().len(), 3);
}

#[test]
fn a_page_that_is_right_side_up_costs_no_extra_looks() {
    let (url, seen) = upright_engine();
    let d = tempfile::tempdir().unwrap();
    let p = marked_page(d.path(), 0);
    let t =
        handwriting::transcribe_cfg(&Backend::gateway(&url, None), &p, &cfg(None, Quality::Fast))
            .unwrap();
    assert_eq!((t.text.as_str(), t.calls), (LETTER, 1));
    assert_eq!(seen.lock().unwrap().len(), 1);
}

#[test]
fn a_page_nobody_can_read_in_any_position_is_not_turned() {
    let (url, seen) = engine(&["m"], Box::new(|_| "xkrt wqzp bnvc tzzk plmn".into()));
    let d = tempfile::tempdir().unwrap();
    let p = marked_page(d.path(), 0);
    let t =
        handwriting::transcribe_cfg(&Backend::gateway(&url, None), &p, &cfg(None, Quality::Fast))
            .unwrap();
    assert_eq!(t.text, "xkrt wqzp bnvc tzzk plmn");
    // one look as it is, three turned looks, then it stays as it was (the first look is reused)
    assert_eq!(seen.lock().unwrap().len(), 4);
}

fn voting_engine(final_reply: &'static str) -> (String, Arc<Mutex<Vec<Value>>>) {
    engine(
        &["m"],
        Box::new(move |v| {
            if picture_kind(v).is_none() {
                return final_reply.to_string();
            }
            let p = prompt_of(v);
            if p.contains("letter by letter") {
                "Am sosit la Brașov pe 3 mai.".into()
            } else if p.contains("digits, dates") {
                "Am sosit la Brașov pe 8 mai.".into()
            } else {
                "Am sosit la Brasov pe 3 mai.".into()
            }
        }),
    )
}

#[test]
fn max_reads_three_ways_each_asked_differently_and_the_model_votes() {
    let (url, seen) = voting_engine("Am sosit la Brașov pe 3 mai.");
    let d = tempfile::tempdir().unwrap();
    let p = page_png(d.path(), 900, 600);
    let t =
        handwriting::transcribe_cfg(&Backend::gateway(&url, None), &p, &cfg(None, Quality::Max))
            .unwrap();
    assert_eq!(t.text, "Am sosit la Brașov pe 3 mai.");
    assert_eq!(t.calls, 3);
    let all = seen.lock().unwrap().clone();
    let pics: Vec<String> = all.iter().filter_map(picture_kind).collect();
    assert_eq!(
        pics,
        ["data:image/png", "data:image/jpeg", "data:image/png"],
        "enhanced, plain, high contrast"
    );
    let vote = all.iter().find(|v| picture_kind(v).is_none()).unwrap();
    let pr = prompt_of(vote);
    assert!(
        pr.starts_with("3 readings") && pr.contains("<<READING 3>>"),
        "{pr}"
    );
}

#[test]
fn when_the_vote_is_a_comment_the_reading_most_like_the_others_stands() {
    let (url, _) = voting_engine("Iată transcrierea finală, sper că vă ajută.");
    let d = tempfile::tempdir().unwrap();
    let p = page_png(d.path(), 900, 600);
    let t =
        handwriting::transcribe_cfg(&Backend::gateway(&url, None), &p, &cfg(None, Quality::Max))
            .unwrap();
    // the readings with "3 mai" agree with each other more than the one with "8 mai"
    assert!(t.text.contains("3 mai"), "{}", t.text);
    assert!(!t.text.contains("Iată"), "{}", t.text);
}

#[test]
fn the_reading_is_polished_chatter_names_and_diacritics() {
    let (url, _) = engine(
        &["m"],
        Box::new(|_| {
            "Here is the transcription:\n\nAm ajuns la Brasov \u{15f}i am vorbit cu Ion.\n\nNote: one word was unclear.".into()
        }),
    );
    let d = tempfile::tempdir().unwrap();
    let p = page_png(d.path(), 900, 600);
    let mut c = cfg(None, Quality::Fast);
    c.words = vec!["Brașov".into()];
    let t = handwriting::transcribe_cfg(&Backend::gateway(&url, None), &p, &c).unwrap();
    assert_eq!(t.text, "Am ajuns la Brașov și am vorbit cu Ion.");
}

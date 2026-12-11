//! End-to-end checks of the newer commands (exam, gaps, ladder, night, receipt, standing, devil,
//! xsearch, hand, trail, lend/borrow), run against the built binary with a temp home, offline.
use std::process::{Command, Stdio};

fn bin(home: &std::path::Path, args: &[&str]) -> (bool, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_cartacolibri"))
        .arg("--home")
        .arg(home)
        .args(args)
        .env_remove("COLI_URL")
        .output()
        .unwrap();
    let mut t = String::from_utf8_lossy(&o.stdout).into_owned();
    t.push_str(&String::from_utf8_lossy(&o.stderr));
    (o.status.success(), t)
}

struct Lib {
    _t: tempfile::TempDir,
    home: std::path::PathBuf,
    docs: std::path::PathBuf,
}

fn library() -> Lib {
    let t = tempfile::tempdir().unwrap();
    let docs = t.path().join("docs");
    std::fs::create_dir_all(&docs).unwrap();
    let w = |n: &str, s: &str| std::fs::write(docs.join(n), s).unwrap();
    w(
        "contract.txt",
        "Nr. 77/2025\nThe payment terms are thirty days after the invoice date. Late payment costs interest.\nThe supplier delivers the ordered goods within ten working days. Prices are listed in Annex 3 and the schedule in Annex 1.\nAs a reply to letter nr. 412/2025, the parties agreed on the following terms of delivery.",
    );
    w(
        "offer.txt",
        "Our offer covers delivery of goods. The payment terms are sixty days. Delivery takes two weeks from the order date.",
    );
    w(
        "annex-1.txt",
        "Annex 1. Schedule of deliveries for the ordered goods, month by month.",
    );
    for i in [101, 102, 104] {
        w(
            &format!("inv-{i}.txt"),
            &format!(
                "Invoice number {i} for the ordered goods, payable within thirty days of the invoice date."
            ),
        );
    }
    w(
        "hu.txt",
        "A fizetési feltételek harminc nap a számla keltétől. A szállító tíz napon belül szállít és a vevő fizet.",
    );
    let home = t.path().join("h");
    assert!(bin(&home, &["add", docs.to_str().unwrap()]).0);
    assert!(bin(&home, &["index"]).0);
    Lib { _t: t, home, docs }
}

#[test]
fn the_exam_grades_search_on_the_librarys_own_sentences() {
    let l = library();
    let (ok, out) = bin(&l.home, &["exam", "--mock", "--answers", "2", "--json"]);
    assert!(ok, "{out}");
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["documents"], 7);
    assert!(v["questions"].as_u64().unwrap() >= 5, "{v}");
    assert_eq!(v["best_mode"], "bm25");
    let g = v["grade"].as_f64().unwrap();
    assert!((1.0..=10.0).contains(&g) && g > 5.0, "{g}");
    assert_eq!(v["answers"]["asked"], 2);
    // meaning search was asked for but there are no vectors: the advice says so
    assert!(
        v["advice"]
            .as_array()
            .unwrap()
            .iter()
            .any(|a| a == "run_embed"),
        "{v}"
    );
}

#[test]
fn gaps_lists_missing_references_and_series_holes() {
    let l = library();
    let (ok, out) = bin(&l.home, &["gaps"]);
    assert!(ok, "{out}");
    assert!(out.contains("Annex 3"), "{out}");
    assert!(
        !out.contains("Annex 1\n"),
        "annex 1 is in the library: {out}"
    );
    assert!(out.contains("nr. 412/2025"), "{out}");
    assert!(!out.contains("77/2025"), "{out}");
    assert!(out.contains("1 missing — 103"), "{out}");
}

#[test]
fn the_ladder_stops_at_the_offline_rung_when_it_covers_the_question() {
    let l = library();
    let rc = l.home.join("r.json");
    let (ok, out) = bin(
        &l.home,
        &[
            "ladder",
            "payment terms invoice date",
            "--mock",
            "--receipt",
            rc.to_str().unwrap(),
            "--json",
        ],
    );
    assert!(ok, "{out}");
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["rung"], "offline");
    assert_eq!(v["steps"].as_array().unwrap().len(), 1);
    assert_eq!(v["steps"][0]["enough"], true);
    // the receipt holds, and stops holding when a source file changes
    let (ok, out) = bin(&l.home, &["receipt", "check", rc.to_str().unwrap()]);
    assert!(ok && out.contains("verdict: holds"), "{out}");
    std::fs::write(l.docs.join("contract.txt"), "Everything was replaced.").unwrap();
    let (ok, out) = bin(&l.home, &["receipt", "check", rc.to_str().unwrap()]);
    assert!(
        !ok && out.contains("file: changed") && out.contains("passage: not found"),
        "{out}"
    );
}

#[test]
fn the_ladder_keeps_the_offline_answer_when_the_engine_is_down() {
    let l = library();
    let (ok, out) = bin(
        &l.home,
        &[
            "ladder",
            "what interest does late payment of the courier surcharge cost on weekends",
            "--url",
            "http://127.0.0.1:9",
        ],
    );
    // the offline rung found passages but does not cover the question; the model rung failed
    assert!(ok, "{out}");
    assert!(out.contains("answered by: offline"), "{out}");
    assert!(out.contains("no answer from the Colibr"), "{out}");
    // nothing retrieved at all: the climb stops at once, no model is tried
    let (ok, out) = bin(
        &l.home,
        &["ladder", "zebra giraffe", "--url", "http://127.0.0.1:9"],
    );
    assert!(ok && !out.contains("no answer from the Colibr"), "{out}");
}

#[test]
fn night_cards_are_made_once_and_answer_without_a_model() {
    let l = library();
    let (ok, out) = bin(&l.home, &["night", "run", "--mock", "--max", "3"]);
    assert!(ok && out.contains("3 cards made"), "{out}");
    let (_, out) = bin(&l.home, &["night", "status"]);
    assert!(out.contains("3 cards made, 4 documents waiting"), "{out}");
    let (ok, out) = bin(&l.home, &["night", "run", "--mock"]);
    assert!(
        ok && out.contains("4 cards made") && out.contains("0 left"),
        "{out}"
    );
    let (_, out) = bin(&l.home, &["night", "run", "--mock"]);
    assert!(out.contains("0 cards made"), "nothing to redo: {out}");
    let (ok, out) = bin(&l.home, &["night", "ask", "payment terms invoice"]);
    assert!(ok && out.contains("contract.txt"), "{out}");
    assert!(!out.contains("**Sources**"), "{out}");
    // a changed document waits for a new card
    std::fs::write(
        l.docs.join("offer.txt"),
        "A new offer: the payment terms are ninety days.",
    )
    .unwrap();
    assert!(bin(&l.home, &["index"]).0);
    let (_, out) = bin(&l.home, &["night", "status"]);
    assert!(out.contains("1 documents waiting"), "{out}");
}

#[test]
fn a_standing_question_reports_only_when_the_answer_changes() {
    let l = library();
    assert!(bin(&l.home, &["standing", "add", "pay", "payment terms"]).0);
    let (ok, out) = bin(&l.home, &["standing", "run", "--mock"]);
    assert!(ok && out.contains("[first] pay"), "{out}");
    let (_, out) = bin(&l.home, &["standing", "run", "--mock"]);
    assert!(out.contains("[same] pay"), "{out}");
    std::fs::write(
        l.docs.join("new.txt"),
        "Payment terms changed: the payment terms are ninety days after the invoice date.",
    )
    .unwrap();
    let (_, out) = bin(&l.home, &["standing", "run", "--mock"]);
    assert!(out.contains("[changed] pay"), "{out}");
    assert!(out.contains("+ Payment terms changed"), "{out}");
    assert!(
        out.contains("new source:") && out.contains("new.txt"),
        "{out}"
    );
    assert!(bin(&l.home, &["standing", "rm", "pay"]).0);
    assert!(!bin(&l.home, &["standing", "run", "nope", "--mock"]).0);
}

#[test]
fn the_devils_advocate_sorts_evidence_into_two_sides() {
    let l = library();
    let (ok, out) = bin(
        &l.home,
        &["devil", "The payment terms are thirty days", "--json"],
    );
    assert!(ok, "{out}");
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["verdict"], "contested");
    assert!(
        v["pro"]["evidence"][0]["path"]
            .as_str()
            .unwrap()
            .ends_with("contract.txt"),
        "{v}"
    );
    assert_eq!(v["contra"]["documents"], 1);
    assert_eq!(v["contra"]["evidence"][0]["why"], "number differs");
    let (_, out) = bin(
        &l.home,
        &["devil", "Penguins swim under the antarctic glaciers"],
    );
    assert!(out.starts_with("no evidence"), "{out}");
}

#[test]
fn a_question_finds_passages_in_another_language_through_given_translations() {
    let l = library();
    let (ok, out) = bin(
        &l.home,
        &[
            "xsearch",
            "payment terms invoice",
            "--mock",
            "--tr",
            "hu: fizetési feltételek számla",
            "--json",
        ],
    );
    assert!(ok, "{out}");
    let v: serde_json::Value = serde_json::from_str(&out[out.find('{').unwrap()..]).unwrap();
    let hits = v["hits"].as_array().unwrap();
    assert_eq!(hits[0]["via"], "orig");
    assert!(
        hits.iter()
            .any(|h| h["via"] == "hu" && h["path"].as_str().unwrap().ends_with("hu.txt")),
        "{v}"
    );
    // without translations and without an engine, only the original is searched, and a note says so
    let (ok, out) = bin(
        &l.home,
        &[
            "xsearch",
            "payment terms invoice",
            "--mock",
            "--langs",
            "hu",
        ],
    );
    assert!(ok && out.contains("not translated into: hu"), "{out}");
    assert!(!out.contains("hu.txt"), "{out}");
}

#[test]
fn hands_and_trail_keep_what_happened_to_a_document() {
    let l = library();
    let p = l.docs.join("contract.txt");
    let p = std::fs::canonicalize(&p).unwrap();
    let p = p.to_str().unwrap();
    let (ok, out) = bin(
        &l.home,
        &["hand", "correct", "Marna", "Mama", "--hand", "bunica"],
    );
    assert!(ok && out.contains("Marna → Mama"), "{out}");
    assert!(bin(&l.home, &["hand", "assign", p, "bunica"]).0);
    let (_, out) = bin(&l.home, &["hand", "list"]);
    assert!(out.contains("bunica: 1 corrections, 1 documents"), "{out}");
    assert!(!bin(&l.home, &["hand", "correct", "same", "same"]).0);
    let (ok, out) = bin(&l.home, &["hand", "reread", p]);
    assert!(ok, "{out}");
    let (ok, out) = bin(&l.home, &["index"]);
    assert!(
        ok && out.contains("updated: 1"),
        "the marked document is read again: {out}"
    );
    let (ok, out) = bin(&l.home, &["trail", p]);
    assert!(ok, "{out}");
    assert!(
        out.contains("indexed") && out.contains("handwriting corrected"),
        "{out}"
    );
    let (_, out) = bin(&l.home, &["trail", "/nowhere/x.txt"]);
    assert!(out.contains("nothing known"), "{out}");
}

#[test]
fn lending_hands_over_only_approved_passages_and_never_a_folder_path() {
    let l = library();
    let port = {
        let s = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        s.local_addr().unwrap().port()
    };
    let (_, token) = bin(&l.home, &["lend", "token"]);
    let token = token.trim().to_string();
    assert!(token.len() >= 32);
    let mut srv = Command::new(env!("CARGO_BIN_EXE_cartacolibri"))
        .arg("--home")
        .arg(&l.home)
        .args(["lend", "serve", "--port", &port.to_string()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let url = format!("http://127.0.0.1:{port}");
    for _ in 0..100 {
        if std::net::TcpStream::connect(("127.0.0.1", port)).is_ok() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let run = || -> Result<(), String> {
        // a wrong token gets nothing
        let (ok, out) = bin(
            &l.home,
            &[
                "borrow",
                &url,
                "payment terms",
                "--token",
                "wrong",
                "--wait",
                "0",
            ],
        );
        if ok || !out.contains("token") {
            return Err(format!("wrong token: {out}"));
        }
        // nothing is handed over before the owner decides
        let (ok, out) = bin(
            &l.home,
            &[
                "borrow",
                &url,
                "payment terms invoice",
                "--token",
                &token,
                "--wait",
                "0",
                "--json",
            ],
        );
        if !ok {
            return Err(out);
        }
        let v: serde_json::Value = serde_json::from_str(&out).map_err(|e| format!("{e}: {out}"))?;
        if v["status"] != "pending" || !v["passages"].as_array().unwrap().is_empty() {
            return Err(format!("before approval: {v}"));
        }
        let id = v["id"].as_str().unwrap().to_string();
        let (_, pending) = bin(&l.home, &["lend", "pending"]);
        if !pending.contains(&id) || !pending.contains("contract.txt") {
            return Err(format!("pending: {pending}"));
        }
        let (ok, out) = bin(&l.home, &["lend", "approve", &id, "--only", "1"]);
        if !ok || !out.contains("1 passage(s)") {
            return Err(out);
        }
        // the same request, read again through the lending port
        let mut a = std::net::TcpStream::connect(("127.0.0.1", port)).map_err(|e| e.to_string())?;
        use std::io::{Read, Write};
        write!(a, "GET /lend/answer?id={id} HTTP/1.1\r\nHost: x\r\nAuthorization: Bearer {token}\r\nConnection: close\r\n\r\n").unwrap();
        let mut resp = String::new();
        a.read_to_string(&mut resp).map_err(|e| e.to_string())?;
        if !resp.contains("\"approved\"") || resp.matches("\"passage\"").count() != 1 {
            return Err(format!("after approval: {resp}"));
        }
        let docs = l.docs.to_string_lossy().into_owned();
        if resp.contains(&docs) || resp.contains("/docs/") {
            return Err(format!("a folder path leaked: {resp}"));
        }
        // a denied request hands over nothing
        let (_, out) = bin(
            &l.home,
            &[
                "borrow",
                &url,
                "delivery of goods",
                "--token",
                &token,
                "--wait",
                "0",
                "--json",
            ],
        );
        let v: serde_json::Value = serde_json::from_str(&out).map_err(|e| format!("{e}: {out}"))?;
        let id2 = v["id"].as_str().unwrap().to_string();
        bin(&l.home, &["lend", "deny", &id2]);
        let mut a = std::net::TcpStream::connect(("127.0.0.1", port)).map_err(|e| e.to_string())?;
        write!(a, "GET /lend/answer?id={id2} HTTP/1.1\r\nHost: x\r\nAuthorization: Bearer {token}\r\nConnection: close\r\n\r\n").unwrap();
        let mut resp = String::new();
        a.read_to_string(&mut resp).map_err(|e| e.to_string())?;
        if !resp.contains("\"denied\"") || resp.contains("\"passage\"") {
            return Err(format!("after denial: {resp}"));
        }
        Ok(())
    };
    let r = run();
    let _ = srv.kill();
    let _ = srv.wait();
    r.unwrap();
}

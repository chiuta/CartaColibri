//! Hostile input against the newer analyses: forged receipts, a stalled lending client, odd
//! corrections, a damaged trail, control characters from another machine.
use cartacolibri::{devil, hands, lend, locate, receipt, trail};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};

fn home() -> (tempfile::TempDir, String) {
    let t = tempfile::tempdir().unwrap();
    let h = t.path().join("h");
    std::fs::create_dir_all(&h).unwrap();
    let s = h.to_str().unwrap().to_string();
    (t, s)
}

fn lib_with_text() -> (tempfile::TempDir, String) {
    let (t, h) = home();
    let docs = t.path().join("docs");
    std::fs::create_dir_all(&docs).unwrap();
    std::fs::write(
        docs.join("a.txt"),
        "The payment terms are thirty days after the invoice date.",
    )
    .unwrap();
    let mut l = cartacolibri::library::Library::open(Some(&h), true).unwrap();
    l.add_root(docs.to_str().unwrap()).unwrap();
    l.update(None, &mut |_| {}).unwrap();
    (t, h)
}

#[test]
fn lending_refuses_every_request_without_the_exact_token() {
    let (_t, h) = lib_with_text();
    let tok = "a".repeat(48);
    for auth in [
        None,
        Some(""),
        Some("Bearer"),
        Some("Bearer "),
        Some("bearer aaaa"),
        Some(&format!("Basic {tok}")[..]),
        Some(&format!("Bearer {}", &tok[..47])[..]),
        Some(&format!("Bearer {tok}x")[..]),
    ] {
        let (code, _) = lend::route(Some(&h), &tok, "POST", "/lend/ask", auth, "x", b"{}");
        assert_eq!(code, 401, "{auth:?}");
    }
    let ok = format!("Bearer {tok}");
    let (code, _) = lend::route(Some(&h), &tok, "GET", "/etc/passwd", Some(&ok), "x", b"");
    assert_eq!(code, 404);
}

#[test]
fn text_from_a_borrower_is_cleaned_and_concurrent_questions_all_land() {
    let (_t, h) = lib_with_text();
    let tok = "b".repeat(48);
    let auth = format!("Bearer {tok}");
    let (code, v) = lend::route(
        Some(&h),
        &tok,
        "POST",
        "/lend/ask",
        Some(&auth),
        "evil\u{1b}[2J host",
        br#"{"question":"payment \u001b[31m terms\u0007 thirty"}"#,
    );
    assert_eq!(code, 200, "{v}");
    let q = lend::queue(std::path::Path::new(&h));
    assert!(!q[0].question.contains('\u{1b}') && !q[0].from.contains('\u{1b}'));
    // 30 borrowers at once: none is lost to a half-written queue
    let ths: Vec<_> = (0..30)
        .map(|i| {
            let (h, tok, auth) = (h.clone(), tok.clone(), auth.clone());
            std::thread::spawn(move || {
                let b = format!(r#"{{"question":"payment terms number {i} please"}}"#);
                lend::route(
                    Some(&h),
                    &tok,
                    "POST",
                    "/lend/ask",
                    Some(&auth),
                    "x",
                    b.as_bytes(),
                )
                .0
            })
        })
        .collect();
    let ok = ths
        .into_iter()
        .map(|t| t.join().unwrap())
        .filter(|c| *c == 200)
        .count();
    assert_eq!(lend::queue(std::path::Path::new(&h)).len(), 1 + ok);
    assert_eq!(ok, 30);
    // an enormous or non-JSON body is an error, not a crash
    for b in [&b"not json"[..], &b"[]"[..], &b"{\"question\":5}"[..]] {
        let (c, _) = lend::route(Some(&h), &tok, "POST", "/lend/ask", Some(&auth), "x", b);
        assert_eq!(c, 400);
    }
}

#[test]
fn the_token_file_is_private_and_a_stalled_client_does_not_block_the_others() {
    let (_t, h) = lib_with_text();
    let hp = std::path::Path::new(&h);
    let tok = lend::token(hp).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let m = std::fs::metadata(hp.join("lend.token"))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(m & 0o077, 0, "token readable by others: {m:o}");
    }
    let port = {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        l.local_addr().unwrap().port()
    };
    let h2 = h.clone();
    std::thread::spawn(move || {
        let _ = lend::serve(&format!("127.0.0.1:{port}"), Some(h2));
    });
    std::thread::sleep(Duration::from_millis(500));
    // three clients promise a body and never send it
    let stalled: Vec<TcpStream> = (0..3)
        .map(|_| {
            let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
            write!(s, "POST /lend/ask HTTP/1.1\r\nHost: x\r\nAuthorization: Bearer {tok}\r\nContent-Length: 100\r\n\r\n{{").unwrap();
            s
        })
        .collect();
    std::thread::sleep(Duration::from_millis(300));
    let t0 = Instant::now();
    let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
    s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    let body = r#"{"question":"payment terms thirty days"}"#;
    write!(s, "POST /lend/ask HTTP/1.1\r\nHost: x\r\nAuthorization: Bearer {tok}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
    let mut out = String::new();
    s.read_to_string(&mut out).unwrap();
    assert!(out.contains("200 OK") && out.contains("pending"), "{out}");
    assert!(t0.elapsed() < Duration::from_secs(4));
    drop(stalled);
}

#[test]
fn a_forged_receipt_cannot_make_the_checker_read_a_device_or_trust_an_edit() {
    let r = receipt::Receipt {
        version: receipt::VERSION,
        made_at: 1,
        question: "q".into(),
        answer: "a".into(),
        found: true,
        model: "m".into(),
        grounding: 90,
        sources: vec![receipt::Source {
            label: "S1".into(),
            path: "/dev/zero".into(),
            size: 1,
            sha256: "00".repeat(32),
            passage: "x ".repeat(100_000),
        }],
        seal: "0".repeat(64),
    };
    let t0 = Instant::now();
    let c = receipt::check(&r, None, false);
    assert!(t0.elapsed() < Duration::from_secs(5));
    assert!(!c.seal_ok);
    assert_eq!(c.verdict, "does not hold");
    assert!(receipt::parse("{\"version\":1}").is_err());
    assert!(receipt::parse("\u{feff}").is_err());
}

#[test]
fn corrections_survive_odd_words_and_a_damaged_trail_is_read_around() {
    let c = |w: &str, r: &str| hands::Correction {
        wrong: w.into(),
        right: r.into(),
        count: 1,
    };
    // the replacement contains the misreading; the text is only rewritten once
    let (t, n) = hands::apply("Marna, Marna! xMarna Marnaş", &[c("Marna", "Marna-Mama")]);
    assert_eq!(
        (t.as_str(), n),
        ("Marna-Mama, Marna-Mama! xMarna Marnaş", 2)
    );
    let (t, n) = hands::apply("ţară țară", &[c("țară", "tara")]);
    assert_eq!((t.as_str(), n), ("ţară tara", 1));
    assert_eq!(hands::apply("", &[c("a", "b")]).1, 0);
    let (_t, h) = home();
    let hp = std::path::Path::new(&h);
    for w in ["", "  ", "a\nb", "[x]", "`x`", &"w".repeat(61)] {
        assert!(hands::correct(hp, "d", w, "ok").is_err(), "{w:?}");
    }
    assert!(hands::correct(hp, "../x", "a", "b").is_err());
    // a torn and a hostile line in the trail
    trail::record(hp, "/a", "uploaded", "");
    let mut f = std::fs::OpenOptions::new()
        .append(true)
        .open(hp.join("trail.jsonl"))
        .unwrap();
    writeln!(f, "{{\"t\":1,\"path\":").unwrap();
    writeln!(f, "\u{0}\u{0}garbage").unwrap();
    drop(f);
    trail::record(hp, "/a", "renamed", "line\nbreak \"quote\"");
    let e = trail::recorded(hp);
    assert_eq!(e.len(), 2);
    assert!(e[1].detail.contains("line"));
}

#[test]
fn locating_a_passage_never_panics_on_empty_missing_or_hostile_input() {
    let (t, _) = home();
    let p = t.path().join("a.txt");
    std::fs::write(&p, "plain text").unwrap();
    assert!(locate::locate(&p, "").is_err());
    assert!(locate::locate(&t.path().join("nope.png"), "x y z").is_err());
    assert!(locate::locate(&p, &"word ".repeat(50_000)).is_err());
    let (pages, words) = locate::words_from_tsv("garbage\n1\t2\t3\n\u{0}\t\t\t\t\t\t\t\t\t\t\t\n");
    assert!(locate::find_region(&pages, &words, "anything at all here").is_none());
    let (pages, words) = locate::words_from_bbox("<page width=\"x\"><word xMin=\"NaN\">a</word>");
    assert!(locate::find_region(&pages, &words, "a b c d e f").is_none());
}

#[test]
fn the_devils_advocate_reads_odd_numbers_without_surprises() {
    for (c, s) in [
        ("payment in 30 days", "payment in 1,5e308 days"),
        ("payment in 30 days", "payment in ٣٠ days"),
        (
            "payment in 30 days",
            "payment in 99999999999999999999999999 days",
        ),
        ("", ""),
        ("no", "not"),
    ] {
        let _ = devil::stance(c, s);
    }
}

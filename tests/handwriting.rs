//! Handwritten letters: a photo goes to a (fake) engine that can see pictures, the transcription is
//! indexed like any text, and the `letters` task keeps only the events.

use cartacolibri::carta::{self, Backend, Options};
use cartacolibri::handwriting;
use cartacolibri::library::Library;
use std::sync::{Arc, Mutex};

const LETTER: &str = "Dragă Ana,\nTe îmbrățișez cu drag și sper că ești sănătoasă.\nAm sosit la Brașov pe 3 mai 1912, după o călătorie lungă.\nMâine ne întâlnim cu notarul pentru a semna actul.\nCu drag, Ion";

/// An engine that lists one model and answers every chat with the letter, keeping what it was sent.
fn fake_engine() -> (String, Arc<Mutex<Vec<String>>>) {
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
                r#"{"data":[{"id":"vision-test"}]}"#.to_string()
            } else {
                s2.lock().unwrap().push(body);
                serde_json::json!({"choices":[{"message":{"content": format!("```\n{LETTER}\n```")}}]})
                    .to_string()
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

#[test]
fn a_photo_is_sent_as_a_picture_and_comes_back_as_text() {
    let (url, seen) = fake_engine();
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("scrisoare.jpg");
    std::fs::write(&p, [0xff, 0xd8, 0xff, 0xe0, 1, 2, 3]).unwrap();
    let t = handwriting::transcribe_with(&Backend::gateway(&url, None), &p).unwrap();
    assert!(t.starts_with("Dragă Ana") && !t.contains("```"), "{t}");
    let sent = seen.lock().unwrap()[0].clone();
    assert!(
        sent.contains("\"image_url\"") && sent.contains("data:image/jpeg;base64,/9j/4A"),
        "{sent}"
    );
    assert!(
        sent.contains("vision-test"),
        "the first listed model is used: {sent}"
    );
    assert!(
        sent.contains("[illegible]"),
        "the prompt asks not to guess: {sent}"
    );
}

#[test]
fn formats_the_models_do_not_take_are_refused_with_a_reason() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("scan.tif");
    std::fs::write(&p, b"II*\0").unwrap();
    let e = handwriting::transcribe_with(&Backend::mock(), &p).unwrap_err();
    assert!(e.contains("PNG, JPG"), "{e}");
}

#[test]
fn letters_in_a_photo_are_indexed_and_summarised_as_events_only() {
    let (url, _) = fake_engine();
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

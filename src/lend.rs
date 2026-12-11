//! Lending between libraries: another CartaColibri on your network may put a question to yours.
//! Your library looks up the passages (no model is involved), and they wait for you. Only the
//! passages you approve are handed over — a file name and the text of the passage, never a file,
//! never a folder path.
//!
//! Off unless you run `cartacolibri lend serve`. Every request needs your token. The traffic is
//! plain HTTP: use it on a network you trust.
use crate::library::{Filter, Library, Res, fold};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::io::Read;
use std::path::Path;
use std::time::Duration;

pub const MAX_PENDING: usize = 50;
pub const MAX_QUESTION: usize = 1000;
pub const MAX_PASSAGES: usize = 6;
const KEEP_DAYS: i64 = 30;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Passage {
    /// file name only — the folder it is in is never sent
    pub name: String,
    pub passage: String,
    /// set by the owner: only approved passages are ever returned
    #[serde(default)]
    pub approved: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Request {
    pub id: String,
    pub t: i64,
    pub from: String,
    pub question: String,
    /// `pending` | `approved` | `denied`
    pub status: String,
    pub passages: Vec<Passage>,
}

fn file(home: &Path) -> std::path::PathBuf {
    home.join("lend-queue.json")
}

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub fn queue(home: &Path) -> Vec<Request> {
    let mut v: Vec<Request> = std::fs::read_to_string(file(home))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    let cut = now() - KEEP_DAYS * 86_400;
    v.retain(|r| r.t >= cut);
    v
}

fn lock() -> std::sync::MutexGuard<'static, ()> {
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

/// Written while the caller holds [`lock`], so two requests never overwrite each other.
fn store(home: &Path, v: &[Request]) -> Res<()> {
    let f = file(home);
    let tmp = f.with_extension("tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(v).unwrap()).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &f).map_err(|e| e.to_string())
}
static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// The secret a borrower must present. Made on first use, readable by the owner only.
pub fn token(home: &Path) -> Res<String> {
    let p = home.join("lend.token");
    if let Ok(t) = std::fs::read_to_string(&p)
        && t.trim().len() >= 32
    {
        return Ok(t.trim().to_string());
    }
    let mut b = [0u8; 24];
    getrandom::fill(&mut b).map_err(|e| format!("no random numbers for a token: {e}"))?;
    let t = hex::encode(b);
    // made private from the first byte, never world-readable even for an instant
    let mut o = std::fs::OpenOptions::new();
    o.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.mode(0o600);
    }
    use std::io::Write;
    o.open(&p)
        .and_then(|mut f| f.write_all(t.as_bytes()))
        .map_err(|e| e.to_string())?;
    Ok(t)
}

fn same(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0u8, |d, (x, y)| d | (x ^ y)) == 0
}

/// Text from another machine is shown in a terminal and a page: control characters go.
pub fn clean(t: &str) -> String {
    t.chars()
        .map(|c| if c.is_control() && c != '\n' { ' ' } else { c })
        .collect()
}

fn base(p: &str) -> String {
    p.rsplit(['/', '\\']).next().unwrap_or(p).to_string()
}

/// Looks up passages for a question and queues them for the owner. Nothing is returned to the
/// asker but the id of the request.
pub fn ask(lib: &Library, from: &str, question: &str) -> Res<String> {
    let _lock = lock();
    let question = clean(question);
    let question = question.trim();
    if question.is_empty() || question.chars().count() > MAX_QUESTION {
        return Err(format!("ask a question of up to {MAX_QUESTION} characters"));
    }
    let mut q = queue(&lib.home);
    if q.iter().filter(|r| r.status == "pending").count() >= MAX_PENDING {
        return Err("too many questions are waiting for the owner; try again later".into());
    }
    let words: BTreeSet<String> = fold(question)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() >= 4)
        .map(String::from)
        .collect();
    let hits = if words.is_empty() {
        vec![]
    } else {
        lib.search(
            &words
                .iter()
                .take(10)
                .cloned()
                .collect::<Vec<_>>()
                .join(" OR "),
            &Filter {
                limit: Some(MAX_PASSAGES * 3),
                ..Default::default()
            },
        )
        .unwrap_or_default()
    };
    let mut seen = BTreeSet::new();
    let passages: Vec<Passage> = hits
        .into_iter()
        .filter(|h| seen.insert(h.id))
        .take(MAX_PASSAGES)
        .map(|h| Passage {
            name: base(&h.path),
            passage: clean(&h.snippet).chars().take(1500).collect(),
            approved: false,
        })
        .collect();
    let mut b = [0u8; 8];
    getrandom::fill(&mut b).map_err(|e| e.to_string())?;
    let id = hex::encode(b);
    q.push(Request {
        id: id.clone(),
        t: now(),
        from: clean(from).chars().take(80).collect(),
        question: question.to_string(),
        status: "pending".into(),
        passages,
    });
    // the queue stays small: the oldest decided requests make room
    while q.len() > 500 {
        match q.iter().position(|r| r.status != "pending") {
            Some(i) => {
                q.remove(i);
            }
            None => break,
        }
    }
    store(&lib.home, &q)?;
    Ok(id)
}

/// The owner's decision. `only` = the 1-based passages to hand over (None = all of them).
pub fn approve(home: &Path, id: &str, only: Option<&[usize]>) -> Res<usize> {
    let _lock = lock();
    let mut q = queue(home);
    let r = q
        .iter_mut()
        .find(|r| r.id == id)
        .ok_or_else(|| format!("no request with the id {id}"))?;
    let mut n = 0;
    for (i, p) in r.passages.iter_mut().enumerate() {
        p.approved = only.is_none_or(|o| o.contains(&(i + 1)));
        n += p.approved as usize;
    }
    r.status = "approved".into();
    store(home, &q)?;
    Ok(n)
}

pub fn deny(home: &Path, id: &str) -> Res<()> {
    let _lock = lock();
    let mut q = queue(home);
    let r = q
        .iter_mut()
        .find(|r| r.id == id)
        .ok_or_else(|| format!("no request with the id {id}"))?;
    r.status = "denied".into();
    r.passages.iter_mut().for_each(|p| p.approved = false);
    store(home, &q)
}

/// What the asker may see: the status, and the approved passages once there are any.
pub fn answer(home: &Path, id: &str) -> Option<Value> {
    let q = queue(home);
    let r = q.iter().find(|r| r.id == id)?;
    let passages: Vec<Value> = if r.status == "approved" {
        r.passages
            .iter()
            .filter(|p| p.approved)
            .map(|p| json!({"name": p.name, "passage": p.passage}))
            .collect()
    } else {
        vec![]
    };
    Some(json!({"id": r.id, "status": r.status, "passages": passages}))
}

fn reply(req: tiny_http::Request, code: u16, v: Value) {
    let h = tiny_http::Header::from_bytes("Content-Type", "application/json").unwrap();
    let _ = req.respond(
        tiny_http::Response::from_string(v.to_string())
            .with_status_code(code)
            .with_header(h),
    );
}

/// One request of a borrower. Split from [`serve`] so it can be tested without a socket.
pub fn route(
    home: Option<&str>,
    token: &str,
    method: &str,
    url: &str,
    auth: Option<&str>,
    from: &str,
    body: &[u8],
) -> (u16, Value) {
    let given = auth.and_then(|a| a.strip_prefix("Bearer ")).unwrap_or("");
    if !same(given.trim(), token) {
        return (
            401,
            json!({"error": "this library lends only to those who have its token"}),
        );
    }
    let lib = match Library::open(home, false) {
        Ok(l) => l,
        Err(e) => return (500, json!({"error": e})),
    };
    let (path, query) = url.split_once('?').unwrap_or((url, ""));
    match (method, path) {
        ("POST", "/lend/ask") => {
            let q = serde_json::from_slice::<Value>(body)
                .ok()
                .and_then(|j| j["question"].as_str().map(String::from))
                .unwrap_or_default();
            match ask(&lib, from, &q) {
                Ok(id) => (200, json!({"id": id, "status": "pending"})),
                Err(e) => (400, json!({"error": e})),
            }
        }
        ("GET", "/lend/answer") => {
            let id = query
                .split('&')
                .find_map(|kv| kv.strip_prefix("id="))
                .unwrap_or("");
            match answer(&lib.home, id) {
                Some(v) => (200, v),
                None => (404, json!({"error": "no such request"})),
            }
        }
        _ => (
            404,
            json!({"error": "this library answers /lend/ask and /lend/answer only"}),
        ),
    }
}

fn handle(mut req: tiny_http::Request, home: Option<&str>, tok: &str) {
    let mut body = Vec::new();
    let too_big = req.body_length().is_some_and(|n| n > 16 * 1024)
        || req
            .as_reader()
            .take(16 * 1024 + 1)
            .read_to_end(&mut body)
            .is_err()
        || body.len() > 16 * 1024;
    if too_big {
        reply(req, 413, json!({"error": "request too large"}));
        return;
    }
    let auth = req
        .headers()
        .iter()
        .find(|h| {
            h.field
                .as_str()
                .as_str()
                .eq_ignore_ascii_case("authorization")
        })
        .map(|h| h.value.as_str().to_string());
    let from = req
        .remote_addr()
        .map(|a| a.ip().to_string())
        .unwrap_or_default();
    let (code, v) = route(
        home,
        tok,
        req.method().as_str(),
        req.url(),
        auth.as_deref(),
        &from,
        &body,
    );
    // a wrong token is answered slowly, so guessing is not worth trying
    if code == 401 {
        std::thread::sleep(Duration::from_millis(500));
    }
    reply(req, code, v);
}

/// Listens for borrowers until the process is stopped.
pub fn serve(addr: &str, home: Option<String>) -> Res<()> {
    let h = crate::library::state_dir(home.as_deref())?;
    let tok = token(&h)?;
    let server =
        tiny_http::Server::http(addr).map_err(|e| format!("cannot listen on {addr}: {e}"))?;
    let active = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    for req in server.incoming_requests() {
        use std::sync::atomic::Ordering::SeqCst;
        // every borrower gets a thread, so one that never finishes sending cannot hold the others
        if active.fetch_add(1, SeqCst) >= 16 {
            active.fetch_sub(1, SeqCst);
            reply(req, 503, json!({"error": "too many borrowers at once"}));
            continue;
        }
        let (active, tok, home) = (active.clone(), tok.clone(), home.clone());
        std::thread::spawn(move || {
            handle(req, home.as_deref(), &tok);
            active.fetch_sub(1, SeqCst);
        });
    }
    Ok(())
}

fn agent(t: Duration) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(t))
        .http_status_as_error(false)
        .build()
        .into()
}

fn base_url(u: &str) -> Res<String> {
    let u = u.trim().trim_end_matches('/');
    if !(u.starts_with("http://") || u.starts_with("https://")) {
        return Err("give the other library's address as http://HOST:PORT".into());
    }
    Ok(u.to_string())
}

/// Puts a question to another library and waits up to `wait` for its owner to decide.
/// Returns the last status seen (`pending`, `approved`, `denied`) with the approved passages.
pub fn borrow(url: &str, token: &str, question: &str, wait: Duration) -> Res<Value> {
    let base = base_url(url)?;
    let a = agent(Duration::from_secs(15));
    let auth = format!("Bearer {token}");
    let mut r = a
        .post(&format!("{base}/lend/ask"))
        .header("Authorization", &auth)
        .send_json(json!({"question": question}))
        .map_err(|e| format!("the other library did not answer at {base}: {e}"))?;
    let code = r.status().as_u16();
    let v: Value = r
        .body_mut()
        .read_json()
        .map_err(|e| format!("unreadable answer: {e}"))?;
    if code != 200 {
        return Err(v["error"]
            .as_str()
            .unwrap_or("the other library refused")
            .to_string());
    }
    let id = v["id"].as_str().unwrap_or("").to_string();
    let t0 = std::time::Instant::now();
    loop {
        let mut r = a
            .get(&format!("{base}/lend/answer?id={id}"))
            .header("Authorization", &auth)
            .call()
            .map_err(|e| format!("the other library stopped answering: {e}"))?;
        let v: Value = r
            .body_mut()
            .read_json()
            .map_err(|e| format!("unreadable answer: {e}"))?;
        if v["status"] != "pending" || t0.elapsed() >= wait {
            return Ok(v);
        }
        std::thread::sleep(Duration::from_secs(3).min(wait));
    }
}

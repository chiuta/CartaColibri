//! Commands of the newer analyses: exam, gaps, ladder, night, receipt, standing, devil, xsearch,
//! locate, hand, trail, lend and borrow.
use crate::cli_more::Model;
use cartacolibri::carta::Backend;
use cartacolibri::library::Library;
use cartacolibri::{
    devil, exam, gaps, hands, ladder, lend, locate, night, receipt, semantic, standing, trail,
    xlang,
};
use clap::Subcommand;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

type Res<T> = Result<T, String>;

#[derive(Subcommand, Clone)]
pub enum Ideas {
    /// the library's own exam: questions made from your documents grade every search mode (and, with --answers, the answers)
    Exam {
        /// how many questions (one per document at most)
        #[arg(long, default_value_t = 40)]
        n: usize,
        #[arg(long)]
        group: Option<String>,
        /// modes to compare, comma-separated
        #[arg(long, default_value = "bm25,semantic,hybrid")]
        modes: String,
        /// also put this many questions to the chat and grade the answers (one model call each)
        #[arg(long, default_value_t = 0)]
        answers: usize,
        #[arg(long)]
        embed_model: Option<String>,
        #[command(flatten)]
        model: Model,
        #[arg(long)]
        json: bool,
    },
    /// what is missing: documents mentioned but absent, holes in numbered series, months with nothing
    Gaps {
        #[arg(long)]
        group: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// answer a question climbing only as far as needed: offline first, then --small models, then the main model
    Ladder {
        question: String,
        /// a smaller model to try before the main one, as for --provider (repeatable, smallest first)
        #[arg(long)]
        small: Vec<String>,
        /// the grounding (0..100) an answer needs to be kept
        #[arg(long, default_value_t = 60)]
        min: u32,
        #[arg(long)]
        group: Option<String>,
        #[arg(long)]
        lang: Option<String>,
        /// save a receipt of the answer to this file
        #[arg(long)]
        receipt: Option<String>,
        #[command(flatten)]
        model: Model,
        #[arg(long)]
        json: bool,
    },
    /// the night shift: make a card (summary, questions, dates, amounts) for every new document
    #[command(subcommand)]
    Night(NightCmd),
    /// receipts: an answer with its passages and a checksum of every source file, checkable without AI
    #[command(subcommand)]
    Receipt(ReceiptCmd),
    /// standing questions: answered again when the library changes; you hear only when the answer differs
    #[command(subcommand)]
    Standing(StandingCmd),
    /// the devil's advocate: what in your library supports a statement and what speaks against it
    Devil {
        claim: String,
        #[arg(long)]
        group: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// ask in one language, find in all: the question is searched in every language of your documents
    Xsearch {
        query: String,
        /// languages to search in, comma-separated codes (default: those found in the library)
        #[arg(long)]
        langs: Option<String>,
        /// your own translations, `code: words` separated by `;` (used instead of the engine)
        #[arg(long)]
        tr: Option<String>,
        /// also translate the passages found into the language of the question (one model call each)
        #[arg(long)]
        gloss: bool,
        #[arg(long)]
        group: Option<String>,
        #[arg(long, default_value_t = 10)]
        limit: usize,
        #[command(flatten)]
        model: Model,
        #[arg(long)]
        json: bool,
    },
    /// where on the page a passage stands (pictures and PDF files): page and rectangles
    Locate {
        path: String,
        passage: String,
        #[arg(long)]
        json: bool,
    },
    /// handwriting profiles: corrections you make are used for the next pages of the same writer
    #[command(subcommand)]
    Hand(HandCmd),
    /// the thread of a document: how it came in and what happened to it since
    Trail {
        path: String,
        #[arg(long)]
        json: bool,
    },
    /// lend to another library on your network: it asks, you approve passages; files are never sent
    #[command(subcommand)]
    Lend(LendCmd),
    /// put a question to another CartaColibri library and wait for the passages its owner approves
    Borrow {
        /// the other library's address, http://HOST:PORT
        url: String,
        question: String,
        /// the token its owner gave you (or env CARTACOLIBRI_LEND_TOKEN)
        #[arg(long, env = "CARTACOLIBRI_LEND_TOKEN", hide_env_values = true)]
        token: String,
        /// seconds to wait for the owner's decision
        #[arg(long, default_value_t = 120)]
        wait: u64,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Subcommand, Clone)]
pub enum NightCmd {
    /// how many documents wait for a card
    Status {
        #[arg(long)]
        group: Option<String>,
    },
    /// make cards until done, --max cards are made or --minutes have passed
    Run {
        #[arg(long)]
        max: Option<usize>,
        #[arg(long)]
        minutes: Option<u64>,
        /// summary only: one model call per document instead of two
        #[arg(long)]
        quick: bool,
        #[arg(long)]
        group: Option<String>,
        #[command(flatten)]
        model: Model,
    },
    /// the card of one document
    Show { path: String },
    /// an instant answer from the cards alone (no model)
    Ask {
        question: String,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Subcommand, Clone)]
pub enum ReceiptCmd {
    /// ask a question and save the receipt of the answer
    Make {
        question: String,
        /// file to write (default: receipt.json)
        #[arg(long, default_value = "receipt.json")]
        out: String,
        #[arg(long)]
        group: Option<String>,
        #[arg(long)]
        lang: Option<String>,
        #[command(flatten)]
        model: Model,
    },
    /// check a receipt against the files on this computer (no AI, no library needed)
    Check {
        file: String,
        /// look for files that are not at their recorded place by name under this folder
        #[arg(long)]
        root: Option<String>,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Subcommand, Clone)]
pub enum StandingCmd {
    /// save a question under a name
    Add {
        name: String,
        question: String,
        #[arg(long)]
        group: Option<String>,
        #[arg(long)]
        lang: Option<String>,
    },
    List,
    Rm {
        name: String,
    },
    /// answer the questions again (all, or the named one) and report what changed
    Run {
        name: Option<String>,
        /// repeat every this many minutes
        #[arg(long)]
        every: Option<u64>,
        #[command(flatten)]
        model: Model,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Subcommand, Clone)]
pub enum HandCmd {
    /// say which writer a document belongs to
    Assign { path: String, hand: String },
    /// record that a reading was wrong: WRONG should have been RIGHT
    Correct {
        wrong: String,
        right: String,
        #[arg(long, default_value = hands::DEFAULT_HAND)]
        hand: String,
    },
    /// drop a correction
    Forget {
        wrong: String,
        #[arg(long, default_value = hands::DEFAULT_HAND)]
        hand: String,
    },
    /// the hands, their corrections and their documents
    List,
    /// read a document again at the next `index`, with the corrections of its hand
    Reread { path: String },
}

#[derive(Subcommand, Clone)]
pub enum LendCmd {
    /// listen for borrowers (leave it running); only this computer unless --bind says otherwise
    Serve {
        #[arg(long, default_value_t = 8766)]
        port: u16,
        /// address to listen on: 127.0.0.1 (this computer) or 0.0.0.0 (your network)
        #[arg(long, default_value = "127.0.0.1")]
        bind: String,
    },
    /// show the token a borrower needs
    Token,
    /// the questions waiting for your decision, with the passages found
    Pending,
    /// hand over the passages of a request (all, or --only 1,3)
    Approve {
        id: String,
        #[arg(long)]
        only: Option<String>,
    },
    Deny {
        id: String,
    },
}

/// The path as the library knows it: an existing file is made absolute.
fn abs(p: &str) -> String {
    std::fs::canonicalize(p)
        .map(|x| x.to_string_lossy().into_owned())
        .unwrap_or_else(|_| p.to_string())
}

fn pretty<T: serde::Serialize>(v: &T) {
    println!("{}", serde_json::to_string_pretty(v).unwrap());
}

fn day(t: i64) -> String {
    let (y, m) = gaps::year_month(t);
    let d = (t.div_euclid(86_400) - days_to(y, m)) + 1;
    format!("{y:04}-{m:02}-{d:02}")
}

/// Days from 1970-01-01 to the first of the month.
fn days_to(y: i64, m: u32) -> i64 {
    let y2 = if m <= 2 { y - 1 } else { y };
    let era = y2.div_euclid(400);
    let yoe = y2.rem_euclid(400);
    let mp = (m as i64 + 9) % 12;
    let doy = (153 * mp + 2) / 5;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

pub fn run(home: Option<&str>, lib: &mut Library, cmd: Ideas) -> Res<()> {
    match cmd {
        Ideas::Exam {
            n,
            group,
            modes,
            answers,
            embed_model,
            model,
            json,
        } => {
            let modes: Vec<semantic::Mode> = modes
                .split(',')
                .filter(|m| !m.trim().is_empty())
                .map(semantic::Mode::parse)
                .collect::<Result<_, _>>()?;
            let be = model.backend()?;
            let em = if be.mock && embed_model.is_none() {
                String::new()
            } else {
                semantic::embed_model_name(&be, embed_model.as_deref())
            };
            let ex = exam::run(lib, &be, &em, group.as_deref(), n, &modes, answers)?;
            if json {
                pretty(&ex);
                return Ok(());
            }
            println!("{} questions from {} documents", ex.questions, ex.documents);
            if !ex.rows.is_empty() {
                println!(
                    "{:<10} {:>6} {:>6} {:>6} {:>6}",
                    "mode", "hit@1", "hit@5", "hit@10", "MRR"
                );
                for r in &ex.rows {
                    println!(
                        "{:<10} {:>6.2} {:>6.2} {:>6.2} {:>6.2}",
                        r.mode, r.hit_at_1, r.hit_at_5, r.hit_at_10, r.mrr
                    );
                }
                println!(
                    "grade: {:.1} / 10 ({})",
                    ex.grade,
                    ex.best_mode.unwrap_or("-")
                );
            }
            if let Some(a) = &ex.answers {
                println!(
                    "answers: {} asked, {} found, {} from the right document, grounding {} / 100",
                    a.asked, a.found, a.right_source, a.avg_grounding
                );
            }
            ex.notes.iter().for_each(|n| println!("note: {n}"));
            for a in &ex.advice {
                println!("→ {}", exam::advice_text(a));
            }
        }
        Ideas::Gaps { group, json } => {
            let docs = lib.documents(group.as_deref())?;
            let texts = cartacolibri::insight::library_texts(lib, group.as_deref())?;
            let g = gaps::gaps(&docs, &texts);
            if json {
                pretty(&g);
                return Ok(());
            }
            for m in &g.missing_refs {
                println!("mentioned, not in the library: {}", m.reference);
                m.mentioned_in.iter().for_each(|p| println!("    in {p}"));
            }
            for s in &g.series {
                println!(
                    "series {}{}…{}: {} missing — {}",
                    s.series,
                    s.first,
                    s.last,
                    s.missing.len(),
                    s.missing
                        .iter()
                        .map(|n| n.to_string())
                        .collect::<Vec<_>>()
                        .join(", ")
                );
            }
            if !g.quiet_months.is_empty() {
                println!("months with no document: {}", g.quiet_months.join(", "));
            }
            if g == gaps::Gaps::default() {
                println!("no gaps found");
            }
        }
        Ideas::Ladder {
            question,
            small,
            min,
            group,
            lang,
            receipt: receipt_out,
            model,
            json,
        } => {
            let mut rungs: Vec<(String, Backend)> = vec![("offline".into(), Backend::mock())];
            for s in &small {
                rungs.push((
                    s.clone(),
                    cartacolibri::providers::backend(s, None, model.allow_cloud)?,
                ));
            }
            if !model.mock {
                let name = model
                    .provider
                    .clone()
                    .or(model.model.clone())
                    .unwrap_or_else(|| "model".into());
                rungs.push((name, model.backend()?));
            }
            let c = ladder::climb(
                lib,
                &rungs,
                &question,
                group.as_deref(),
                lang.as_deref(),
                min.min(100),
            )?;
            let reply = c.reply.as_ref().ok_or_else(|| {
                c.steps
                    .iter()
                    .filter_map(|s| s.error.clone())
                    .next_back()
                    .unwrap_or_else(|| "no rung gave an answer".into())
            })?;
            let rung = c
                .chosen
                .map(|i| c.steps[i].rung.clone())
                .unwrap_or_default();
            if let Some(out) = &receipt_out {
                let r = receipt::make(&question, reply, &rung);
                std::fs::write(out, serde_json::to_string_pretty(&r).unwrap())
                    .map_err(|e| format!("cannot write {out}: {e}"))?;
            }
            if json {
                pretty(
                    &serde_json::json!({"steps": c.steps, "rung": rung, "answer": reply.answer, "found": reply.found,
                    "sources": reply.sources.iter().map(|s| serde_json::json!({"label": s.label, "path": s.path, "passage": s.passage})).collect::<Vec<_>>()}),
                );
                return Ok(());
            }
            for s in &c.steps {
                match &s.error {
                    Some(e) => eprintln!("  {}: {e}", s.rung),
                    None => eprintln!(
                        "  {}: {} ms, grounding {}, covers {}% of the question{}",
                        s.rung,
                        s.ms,
                        s.grounding,
                        s.coverage,
                        if s.enough { " — enough" } else { "" }
                    ),
                }
            }
            eprintln!("answered by: {rung}");
            println!("{}", cartacolibri::tour::plain(&reply.render()));
        }
        Ideas::Night(n) => match n {
            NightCmd::Status { group } => {
                let p = night::pending(lib, group.as_deref())?;
                println!(
                    "{} cards made, {} documents waiting",
                    night::all_cards(lib).len(),
                    p.len()
                );
            }
            NightCmd::Run {
                max,
                minutes,
                quick,
                group,
                model,
            } => {
                let be = model.backend()?;
                let stop = AtomicBool::new(false);
                let home_dir = lib.home.clone();
                let s = night::run(
                    lib,
                    &be,
                    group.as_deref(),
                    max,
                    minutes,
                    quick,
                    &stop,
                    &mut |m| {
                        if let Some(p) = m.strip_prefix("card: ") {
                            trail::record(&home_dir, p, "card made", "");
                        }
                        eprintln!("{m}")
                    },
                )?;
                println!(
                    "{} cards made, {} failed, {} left ({}; {} s)",
                    s.made, s.failed, s.left, s.ended, s.seconds
                );
            }
            NightCmd::Show { path } => match night::card_of(lib, &lib.stored_path(&abs(&path))) {
                Some(c) => {
                    println!("{}\n", c.summary);
                    c.questions.iter().for_each(|q| println!("? {q}"));
                    for (k, v) in [
                        ("dates", &c.dates),
                        ("amounts", &c.amounts),
                        ("contacts", &c.contacts),
                    ] {
                        if !v.is_empty() {
                            println!("{k}: {}", v.join(", "));
                        }
                    }
                    println!("made with: {}", c.model);
                }
                None => {
                    return Err(format!(
                        "no card yet for {path}: run `cartacolibri night run`"
                    ));
                }
            },
            NightCmd::Ask { question, json } => {
                let h = night::ask_cards(&night::all_cards(lib), &question, 5);
                if json {
                    pretty(&h);
                } else if h.is_empty() {
                    println!(
                        "no card covers this: ask the chat, or make cards with `cartacolibri night run`"
                    );
                } else {
                    for x in h {
                        println!("{}", x.path);
                        if let Some(q) = x.question {
                            println!("  answers: {q}");
                        }
                        println!("  {}\n", x.summary.replace('\n', "\n  "));
                    }
                }
            }
        },
        Ideas::Receipt(r) => match r {
            ReceiptCmd::Make {
                question,
                out,
                group,
                lang,
                model,
            } => {
                let be = model.backend()?;
                let mut cs = cartacolibri::carta::ChatSession::new(be.clone());
                cs.group = group;
                cs.answer_lang = lang;
                let reply = cs.ask(lib, &question)?;
                let name = if be.mock {
                    "offline (no model)".to_string()
                } else {
                    model
                        .provider
                        .clone()
                        .or(be.model.clone())
                        .unwrap_or_else(|| "engine default".into())
                };
                let rc = receipt::make(&question, &reply, &name);
                std::fs::write(&out, serde_json::to_string_pretty(&rc).unwrap())
                    .map_err(|e| format!("cannot write {out}: {e}"))?;
                println!("{}", cartacolibri::tour::plain(&reply.render()));
                eprintln!(
                    "receipt: {out} ({} sources, grounding {})",
                    rc.sources.len(),
                    rc.grounding
                );
            }
            ReceiptCmd::Check { .. } => unreachable!("handled before the library is opened"),
        },
        Ideas::Standing(s) => match s {
            StandingCmd::Add {
                name,
                question,
                group,
                lang,
            } => {
                standing::add(lib, &name, &question, group.as_deref(), lang.as_deref())?;
                println!("saved: {name}");
            }
            StandingCmd::List => {
                for s in standing::list(lib) {
                    println!("{}  ({} runs)  {}", s.name, s.runs, s.question);
                }
            }
            StandingCmd::Rm { name } => {
                if !standing::remove(lib, &name)? {
                    return Err(format!("no standing question called '{name}'"));
                }
            }
            StandingCmd::Run {
                name,
                every,
                model,
                json,
            } => {
                let be = model.backend()?;
                loop {
                    let _ = lib.update(None, &mut |_| {});
                    let reports = standing::run(lib, &be, name.as_deref())?;
                    if json {
                        pretty(&reports);
                    } else {
                        for r in &reports {
                            println!("[{}] {} — {}", r.status, r.name, r.question);
                            r.added.iter().for_each(|s| println!("  + {s}"));
                            r.removed.iter().for_each(|s| println!("  - {s}"));
                            r.new_sources
                                .iter()
                                .for_each(|s| println!("  new source: {s}"));
                        }
                    }
                    match every {
                        Some(m) => std::thread::sleep(Duration::from_secs(m.max(1) * 60)),
                        None => break,
                    }
                }
            }
        },
        Ideas::Devil { claim, group, json } => {
            let c = devil::case(lib, &claim, group.as_deref())?;
            if json {
                pretty(&c);
                return Ok(());
            }
            println!("{}: {}", c.verdict, c.claim);
            for (title, side) in [("supports", &c.pro), ("speaks against", &c.contra)] {
                println!(
                    "\n{title}: {} documents, {} independent{}",
                    side.documents,
                    side.independent,
                    if side.newest > 0 {
                        format!(", newest {}", day(side.newest))
                    } else {
                        String::new()
                    }
                );
                for e in &side.evidence {
                    println!("  {} ({})\n    {}", e.path, e.why, e.sentence);
                }
            }
        }
        Ideas::Xsearch {
            query,
            langs,
            tr,
            gloss,
            group,
            limit,
            model,
            json,
        } => {
            let be = model.backend()?;
            let langs: Option<Vec<String>> = langs.map(|l| {
                l.split(',')
                    .map(|x| x.trim().to_string())
                    .filter(|x| !x.is_empty())
                    .collect()
            });
            let given = tr
                .as_deref()
                .map(xlang::parse_translations)
                .unwrap_or_default();
            let own = cartacolibri::carta::detect_lang(&query).to_string();
            let x = xlang::search(
                lib,
                &be,
                &query,
                langs.as_deref(),
                &given,
                group.as_deref(),
                limit,
                gloss.then_some(own.as_str()),
            )?;
            if json {
                pretty(&x);
                return Ok(());
            }
            for (c, t) in &x.translations {
                eprintln!("{c}: {t}");
            }
            x.notes.iter().for_each(|n| eprintln!("note: {n}"));
            for h in &x.hits {
                println!("[{}] {}  {}", h.via, h.hit.path, h.hit.loc);
                println!("    {}", h.hit.snippet.replace('\n', " "));
                if let Some(g) = &h.gloss {
                    println!("    = {}", g.replace('\n', " "));
                }
            }
            if x.hits.is_empty() {
                println!("nothing found in any language");
            }
        }
        Ideas::Locate {
            path,
            passage,
            json,
        } => {
            let r = locate::locate(std::path::Path::new(&path), &passage)?;
            if json {
                pretty(&r);
            } else {
                println!(
                    "page {} ({} × {}), {}% of the passage's words",
                    r.page,
                    r.page_w,
                    r.page_h,
                    (r.matched * 100.0).round()
                );
                for b in &r.rects {
                    println!("  x {:.0}  y {:.0}  w {:.0}  h {:.0}", b.x, b.y, b.w, b.h);
                }
            }
        }
        Ideas::Hand(h) => match h {
            HandCmd::Assign { path, hand } => {
                let path = lib.stored_path(&abs(&path));
                hands::assign(&lib.home, &path, &hand)?;
                println!("{path} → {hand}");
            }
            HandCmd::Correct { wrong, right, hand } => {
                let n = hands::correct(&lib.home, &hand, &wrong, &right)?;
                println!(
                    "{hand}: {wrong} → {right} (corrected {n} time(s)); used from the next reading"
                );
            }
            HandCmd::Forget { wrong, hand } => {
                if !hands::forget(&lib.home, &hand, &wrong)? {
                    return Err(format!("{hand} has no correction for '{wrong}'"));
                }
            }
            HandCmd::List => {
                let h = hands::load(&lib.home);
                for (name, list) in &h.hands {
                    let docs = h.docs.values().filter(|v| *v == name).count();
                    println!("{name}: {} corrections, {docs} documents", list.len());
                    for c in list {
                        println!("    {} → {} (×{})", c.wrong, c.right, c.count);
                    }
                }
                if h.hands.is_empty() {
                    println!("no corrections yet: `cartacolibri hand correct WRONG RIGHT`");
                }
            }
            HandCmd::Reread { path } => {
                let path = lib.stored_path(&abs(&path));
                if !lib.mark_stale(&path)? {
                    return Err(format!("not in the library: {path}"));
                }
                trail::record(
                    &lib.home,
                    &path,
                    "handwriting corrected",
                    "to be read again",
                );
                println!("{path} will be read again at the next `cartacolibri index`");
            }
        },
        Ideas::Trail { path, json } => {
            let path = lib.stored_path(&abs(&path));
            let t = trail::trail(lib, &path);
            if json {
                pretty(&t);
            } else if t.is_empty() {
                println!("nothing known about {path}");
            } else {
                for e in t {
                    println!(
                        "{}  {}{}{}",
                        day(e.t),
                        e.event,
                        if e.guess { " (guess)" } else { "" },
                        if e.detail.is_empty() {
                            String::new()
                        } else {
                            format!(" — {}", e.detail)
                        }
                    );
                }
            }
        }
        Ideas::Lend(l) => match l {
            LendCmd::Serve { port, bind } => {
                let tok = lend::token(&lib.home)?;
                let addr = format!("{bind}:{port}");
                println!("lending on http://{addr}/  — token: {tok}");
                if bind != "127.0.0.1" && bind != "localhost" {
                    println!(
                        "anyone on this network who has the token can ask; the traffic is not encrypted"
                    );
                }
                println!(
                    "see the questions with `cartacolibri lend pending`; nothing is handed over until you approve"
                );
                return lend::serve(&addr, home.map(String::from));
            }
            LendCmd::Token => println!("{}", lend::token(&lib.home)?),
            LendCmd::Pending => {
                let q = lend::queue(&lib.home);
                let p: Vec<_> = q.iter().filter(|r| r.status == "pending").collect();
                for r in &p {
                    println!("{}  from {}  {}", r.id, r.from, r.question);
                    for (i, x) in r.passages.iter().enumerate() {
                        println!("  {}. {}: {}", i + 1, x.name, x.passage.replace('\n', " "));
                    }
                }
                if p.is_empty() {
                    println!("no questions are waiting");
                }
            }
            LendCmd::Approve { id, only } => {
                let only: Option<Vec<usize>> =
                    only.map(|o| o.split(',').filter_map(|x| x.trim().parse().ok()).collect());
                let n = lend::approve(&lib.home, &id, only.as_deref())?;
                println!("{n} passage(s) handed over");
            }
            LendCmd::Deny { id } => {
                lend::deny(&lib.home, &id)?;
                println!("denied");
            }
        },
        Ideas::Borrow {
            url,
            question,
            token,
            wait,
            json,
        } => {
            let v = lend::borrow(&url, &token, &question, Duration::from_secs(wait))?;
            if json {
                pretty(&v);
                return Ok(());
            }
            match v["status"].as_str() {
                Some("approved") => {
                    for p in v["passages"].as_array().into_iter().flatten() {
                        println!(
                            "{}\n    {}\n",
                            p["name"].as_str().unwrap_or(""),
                            p["passage"].as_str().unwrap_or("").replace('\n', " ")
                        );
                    }
                    if v["passages"].as_array().is_none_or(|a| a.is_empty()) {
                        println!("the owner approved, but no passage was found for this question");
                    }
                }
                Some("denied") => println!("the owner declined"),
                _ => println!(
                    "still waiting for the owner (request {})",
                    v["id"].as_str().unwrap_or("")
                ),
            }
        }
    }
    Ok(())
}

/// `receipt check` needs no library: it reads the receipt and the files it names.
pub fn receipt_check(file: &str, root: Option<&str>, json: bool, ocr: bool) -> Res<()> {
    let text = std::fs::read_to_string(file).map_err(|e| format!("cannot read {file}: {e}"))?;
    let r = receipt::parse(&text)?;
    let c = receipt::check(&r, root.map(std::path::Path::new), ocr);
    if json {
        pretty(&c);
    } else {
        println!("question: {}", r.question);
        println!(
            "seal: {}",
            if c.seal_ok {
                "intact"
            } else {
                "BROKEN — the receipt was changed after it was made"
            }
        );
        for s in &c.sources {
            println!(
                "[{}] {}\n    file: {}   passage: {}",
                s.label, s.path, s.file, s.passage
            );
        }
        println!("verdict: {}", c.verdict);
    }
    if c.verdict == "holds" {
        Ok(())
    } else {
        Err(format!("the receipt {}", c.verdict))
    }
}

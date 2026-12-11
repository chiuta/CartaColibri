//! /carta/* routes of the newer analyses (exam, gaps, ladder, night cards, receipts, standing
//! questions, devil's advocate, cross-language search, passage places, hands, trail, lending).
use crate::api::Req;
use crate::carta::{self, Backend};
use crate::library::Library;
use crate::{
    devil, exam, gaps, hands, ladder, lend, locate, night, receipt, semantic, standing, trail,
    xlang,
};
use serde_json::{Value, json};

type R = Result<Value, (u16, String)>;

fn bad(m: String) -> (u16, String) {
    (400, m)
}

fn body(r: &Req) -> Result<Value, (u16, String)> {
    if r.body.is_empty() {
        Ok(json!({}))
    } else {
        serde_json::from_slice(r.body).map_err(|e| bad(format!("bad JSON: {e}")))
    }
}

fn text<'a>(j: &'a Value, k: &str, max: usize) -> Result<&'a str, (u16, String)> {
    let v = j[k].as_str().unwrap_or("").trim();
    if v.is_empty() || v.chars().count() > max {
        return Err(bad(format!("give '{k}' (up to {max} characters)")));
    }
    Ok(v)
}

fn group_of(lib: &Library, v: Option<&str>) -> Result<Option<String>, (u16, String)> {
    match v.filter(|g| !g.is_empty()) {
        Some(g) if lib.groups().contains_key(g) => Ok(Some(g.to_string())),
        Some(_) => Err(bad("no such group".into())),
        None => Ok(None),
    }
}

fn backend(j: &Value, r: &Req) -> Backend {
    if j["mock"].as_bool().unwrap_or(false) {
        Backend::mock()
    } else {
        Backend::gateway(r.backend_url, None)
    }
}

fn known_path(lib: &Library, path: &str) -> Result<crate::library::Doc, (u16, String)> {
    lib.documents(None)
        .map_err(bad)?
        .into_iter()
        .find(|d| d.path == path)
        .ok_or((404, "not in the library".into()))
}

fn sources_json(reply: &carta::ChatReply) -> Vec<Value> {
    reply
        .sources
        .iter()
        .map(|x| json!({"label": x.label, "path": x.path, "passage": x.passage}))
        .collect()
}

pub fn route(lib: &mut Library, r: &Req) -> R {
    let q = |k: &str| r.query.get(k).map(String::as_str).filter(|v| !v.is_empty());
    Ok(match (r.method, r.route) {
        ("GET" | "POST", "exam") => {
            let group = group_of(lib, q("group"))?;
            let n = q("n")
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(40)
                .clamp(1, 200);
            let mock = q("mock") == Some("1");
            let be = if mock {
                Backend::mock()
            } else {
                Backend::gateway(r.backend_url, None)
            };
            // meaning search is graded only when vectors exist; the engine is not needed otherwise
            let em = if mock {
                String::new()
            } else {
                semantic::embed_model_name(&be, None)
            };
            let modes = [
                semantic::Mode::Bm25,
                semantic::Mode::Semantic,
                semantic::Mode::Hybrid,
            ];
            serde_json::to_value(
                exam::run(lib, &be, &em, group.as_deref(), n, &modes, 0).map_err(bad)?,
            )
            .unwrap()
        }
        ("GET" | "POST", "gaps") => {
            let group = group_of(lib, q("group"))?;
            let docs = lib.documents(group.as_deref()).map_err(bad)?;
            let texts = crate::insight::library_texts(lib, group.as_deref()).map_err(bad)?;
            serde_json::to_value(gaps::gaps(&docs, &texts)).unwrap()
        }
        ("POST", "ladder") => {
            let j = body(r)?;
            let question = text(&j, "q", 4000)?;
            let group = group_of(lib, j["group"].as_str())?;
            let min = j["min"].as_u64().unwrap_or(60).min(100) as u32;
            let mut rungs = vec![("offline".to_string(), Backend::mock())];
            if !j["mock"].as_bool().unwrap_or(false) {
                rungs.push(("model".to_string(), Backend::gateway(r.backend_url, None)));
            }
            let lang = j["lang"]
                .as_str()
                .map(str::trim)
                .filter(|x| !x.is_empty() && x.len() <= 40);
            let c =
                ladder::climb(lib, &rungs, question, group.as_deref(), lang, min).map_err(bad)?;
            let Some(reply) = &c.reply else {
                let e = c.steps.iter().filter_map(|s| s.error.clone()).next_back();
                return Err((502, e.unwrap_or_else(|| "no rung gave an answer".into())));
            };
            for s in &reply.sources {
                trail::record_daily(&lib.home, &s.path, "cited in an answer", "");
            }
            let rung = c
                .chosen
                .map(|i| c.steps[i].rung.clone())
                .unwrap_or_default();
            let gsrc: Vec<(String, String)> = reply
                .sources
                .iter()
                .map(|x| (x.label.clone(), x.passage.clone()))
                .collect();
            json!({"answer": reply.answer, "found": reply.found, "note": reply.note, "rung": rung, "steps": c.steps,
                "grounding": crate::insight::grounding(&reply.answer, &gsrc), "sources": sources_json(reply)})
        }
        ("GET", "night") => {
            let group = group_of(lib, q("group"))?;
            json!({"cards": night::all_cards(lib).len(), "waiting": night::pending(lib, group.as_deref()).map_err(bad)?.len()})
        }
        ("POST", "night/run") => {
            let j = body(r)?;
            let group = group_of(lib, j["group"].as_str())?;
            // a few cards per call, so the page can show progress and be stopped
            let max = j["max"].as_u64().unwrap_or(1).clamp(1, 5) as usize;
            let be = backend(&j, r);
            let stop = std::sync::atomic::AtomicBool::new(false);
            let home = lib.home.clone();
            let mut errors = vec![];
            let s = night::run(
                lib,
                &be,
                group.as_deref(),
                Some(max),
                None,
                j["quick"].as_bool().unwrap_or(false),
                &stop,
                &mut |m| match m.strip_prefix("card: ") {
                    Some(p) => trail::record(&home, p, "card made", ""),
                    None => errors.push(m.to_string()),
                },
            )
            .map_err(bad)?;
            json!({"shift": s, "errors": errors})
        }
        ("GET", "card") => {
            let path = q("path").ok_or(bad("give path".into()))?;
            known_path(lib, path)?;
            json!({"card": night::card_of(lib, path)})
        }
        ("GET", "cards/ask") => {
            let question = q("q").ok_or(bad("give q".into()))?;
            json!({"hits": night::ask_cards(&night::all_cards(lib), question, 5)})
        }
        ("POST", "receipt") => {
            let j = body(r)?;
            let question = text(&j, "question", 4000)?;
            let answer = text(&j, "answer", 200_000)?;
            let mut sources = vec![];
            for s in j["sources"].as_array().into_iter().flatten().take(50) {
                let path = s["path"].as_str().unwrap_or("");
                // only documents of this library are hashed: the page cannot make the server read other files
                known_path(lib, path)?;
                sources.push(carta::ChatSource {
                    label: s["label"].as_str().unwrap_or("").chars().take(8).collect(),
                    path: path.to_string(),
                    passage: s["passage"]
                        .as_str()
                        .unwrap_or("")
                        .chars()
                        .take(4000)
                        .collect(),
                });
            }
            let reply = carta::ChatReply {
                answer: answer.to_string(),
                found: j["found"].as_bool().unwrap_or(true),
                sources,
                checks: vec![],
                note: None,
            };
            let model: String = j["model"]
                .as_str()
                .unwrap_or("")
                .chars()
                .take(120)
                .collect();
            serde_json::to_value(receipt::make(question, &reply, &model)).unwrap()
        }
        ("POST", "receipt/check") => {
            let j = body(r)?;
            let rc: receipt::Receipt = serde_json::from_value(j["receipt"].clone())
                .map_err(|e| bad(format!("not a CartaColibri receipt: {e}")))?;
            if rc.sources.len() > 50 {
                return Err(bad("a receipt has at most 50 sources".into()));
            }
            // files are looked up among the library's own documents only (by path, else by name)
            let docs = lib.documents(None).map_err(bad)?;
            let mut mapped = rc.clone();
            for s in mapped.sources.iter_mut() {
                let name = s.path.rsplit(['/', '\\']).next().unwrap_or("").to_string();
                s.path = docs
                    .iter()
                    .find(|d| d.path == s.path)
                    .or_else(|| {
                        docs.iter()
                            .find(|d| d.path.rsplit(['/', '\\']).next() == Some(name.as_str()))
                    })
                    .map(|d| d.path.clone())
                    .unwrap_or_default();
            }
            let mut c = receipt::check(&mapped, None, false);
            // the seal is judged on the receipt as it was given, not on the remapped copy
            c.seal_ok = receipt::seal_intact(&rc);
            for (sc, s) in c.sources.iter_mut().zip(&rc.sources) {
                sc.path = s.path.clone();
            }
            let all = c
                .sources
                .iter()
                .all(|s| s.file == "same" && s.passage == "found");
            let any = c.sources.iter().any(|s| s.passage == "found");
            c.verdict = if c.seal_ok && all {
                "holds"
            } else if c.seal_ok && any {
                "partly"
            } else {
                "does not hold"
            };
            json!({"check": c, "question": rc.question, "made_at": rc.made_at})
        }
        ("GET", "standing") => json!({"standing": standing::list(lib)}),
        ("POST", "standing") => {
            let j = body(r)?;
            let group = group_of(lib, j["group"].as_str())?;
            standing::add(
                lib,
                text(&j, "name", standing::NAME_MAX)?,
                text(&j, "question", 4000)?,
                group.as_deref(),
                j["lang"]
                    .as_str()
                    .filter(|l| !l.is_empty() && l.len() <= 40),
            )
            .map_err(bad)?;
            json!({"standing": standing::list(lib)})
        }
        ("POST", "standing/rm") => {
            let j = body(r)?;
            standing::remove(lib, text(&j, "name", standing::NAME_MAX)?).map_err(bad)?;
            json!({"standing": standing::list(lib)})
        }
        ("POST", "standing/run") => {
            let j = body(r)?;
            let be = backend(&j, r);
            let name = j["name"].as_str().filter(|n| !n.is_empty());
            let reports = standing::run(lib, &be, name).map_err(|m| {
                if m.starts_with("no answer from the Colibr") {
                    (502, m)
                } else {
                    (400, m)
                }
            })?;
            json!({"reports": reports, "standing": standing::list(lib)})
        }
        ("POST", "devil") => {
            let j = body(r)?;
            let group = group_of(lib, j["group"].as_str())?;
            serde_json::to_value(
                devil::case(lib, text(&j, "claim", 2000)?, group.as_deref()).map_err(bad)?,
            )
            .unwrap()
        }
        ("POST", "xsearch") => {
            let j = body(r)?;
            let group = group_of(lib, j["group"].as_str())?;
            let question = text(&j, "q", 1000)?;
            let langs: Option<Vec<String>> = j["langs"]
                .as_str()
                .filter(|l| !l.trim().is_empty())
                .map(|l| l.split(',').map(|x| x.trim().to_string()).collect());
            let given = j["tr"]
                .as_str()
                .map(xlang::parse_translations)
                .unwrap_or_default();
            let own = carta::detect_lang(question).to_string();
            let be = backend(&j, r);
            let x = xlang::search(
                lib,
                &be,
                question,
                langs.as_deref(),
                &given,
                group.as_deref(),
                20,
                j["gloss"]
                    .as_bool()
                    .unwrap_or(false)
                    .then_some(own.as_str()),
            )
            .map_err(bad)?;
            serde_json::to_value(x).unwrap()
        }
        ("GET", "languages") => {
            json!({"languages": xlang::library_languages(lib, None).map_err(bad)?})
        }
        ("POST", "locate") => {
            let j = body(r)?;
            let d = known_path(lib, text(&j, "path", 4000)?)?;
            let region = locate::locate(std::path::Path::new(&d.path), text(&j, "passage", 4000)?)
                .map_err(|m| (422, m))?;
            json!({"region": region, "id": d.id, "ext": d.ext})
        }
        ("GET", "hands") => serde_json::to_value(hands::load(&lib.home)).unwrap(),
        ("POST", "hands/correct") => {
            let j = body(r)?;
            let hand = j["hand"]
                .as_str()
                .filter(|h| !h.trim().is_empty())
                .unwrap_or(hands::DEFAULT_HAND);
            let n = hands::correct(
                &lib.home,
                hand,
                text(&j, "wrong", 60)?,
                text(&j, "right", 60)?,
            )
            .map_err(bad)?;
            // read the document again with the correction when one is named
            if let Some(p) = j["path"].as_str().filter(|p| !p.is_empty()) {
                known_path(lib, p)?;
                lib.mark_stale(p).map_err(bad)?;
                trail::record(&lib.home, p, "handwriting corrected", "");
            }
            json!({"count": n, "hands": hands::load(&lib.home)})
        }
        ("POST", "hands/assign") => {
            let j = body(r)?;
            let p = text(&j, "path", 4000)?;
            known_path(lib, p)?;
            hands::assign(&lib.home, p, text(&j, "hand", 40)?).map_err(bad)?;
            serde_json::to_value(hands::load(&lib.home)).unwrap()
        }
        ("POST", "hands/forget") => {
            let j = body(r)?;
            let hand = j["hand"]
                .as_str()
                .filter(|h| !h.trim().is_empty())
                .unwrap_or(hands::DEFAULT_HAND);
            hands::forget(&lib.home, hand, text(&j, "wrong", 60)?).map_err(bad)?;
            serde_json::to_value(hands::load(&lib.home)).unwrap()
        }
        ("GET", "trail") => {
            let path = q("path").ok_or(bad("give path".into()))?;
            known_path(lib, path)?;
            json!({"trail": trail::trail(lib, path)})
        }
        ("GET", "lend") => {
            json!({"queue": lend::queue(&lib.home), "token_made": lib.home.join("lend.token").is_file()})
        }
        ("POST", "lend/approve") => {
            let j = body(r)?;
            let only: Option<Vec<usize>> = j["only"].as_array().map(|a| {
                a.iter()
                    .filter_map(|x| x.as_u64().map(|n| n as usize))
                    .collect()
            });
            let n = lend::approve(&lib.home, text(&j, "id", 40)?, only.as_deref()).map_err(bad)?;
            json!({"approved": n, "queue": lend::queue(&lib.home)})
        }
        ("POST", "lend/deny") => {
            let j = body(r)?;
            lend::deny(&lib.home, text(&j, "id", 40)?).map_err(bad)?;
            json!({"queue": lend::queue(&lib.home)})
        }
        _ => return Err((404, "no such carta route".into())),
    })
}

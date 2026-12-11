#!/usr/bin/env python3
"""The 27 languages of CartaColibri and the translation memory behind the 19 added to the original 8.

The original 8 (en ro fr it es pt de hu) are written by hand inside the interface and the
documentation generators. The other 19 live in i18n/<lang>.json as {id: translation}; the ids are made
by `extract` from the English texts, so this is all there is to maintain:

    python3 scripts/i18n.py extract            # writes i18n/source.json (+ work chunks per language)
    python3 scripts/i18n.py check <lang|all>   # merges i18n/work/<lang>/out_*.json, checks them
    python3 scripts/i18n.py status             # which languages are complete

Documentation generators call `extend(...)` to add the 19 languages to every language table in place;
the interface gets i18n/<lang>.json served by the program itself (`GET /i18n/<lang>.json`).
"""
import json, os, re, subprocess, sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
I18N = os.path.join(ROOT, "i18n")
BASE = ["en", "ro", "fr", "it", "es", "pt", "de", "hu"]
# the 19 added languages: Romania's other national-minority languages, Esperanto and Latin
NEW = ["uk", "tr", "crh", "ru", "sr", "sk", "bg", "hr", "el", "yi", "cs", "pl", "hy", "rue", "sq", "mk", "rmy", "eo", "la"]
ALL = BASE + NEW
RTL = {"yi"}
NATIVE = {
    "en": "English", "ro": "Română", "fr": "Français", "it": "Italiano", "es": "Español", "pt": "Português", "de": "Deutsch", "hu": "Magyar",
    "uk": "Українська", "tr": "Türkçe", "crh": "Qırımtatarca", "ru": "Русский", "sr": "Српски", "sk": "Slovenčina", "bg": "Български",
    "hr": "Hrvatski", "el": "Ελληνικά", "yi": "ייִדיש", "cs": "Čeština", "pl": "Polski", "hy": "Հայերեն", "rue": "Русиньскый",
    "sq": "Shqip", "mk": "Македонски", "rmy": "Romani (Vlax)", "eo": "Esperanto", "la": "Latina",
}
ENGLISH = {
    "uk": "Ukrainian", "tr": "Turkish", "crh": "Crimean Tatar (Latin script)", "ru": "Russian", "sr": "Serbian (Cyrillic script)",
    "sk": "Slovak", "bg": "Bulgarian", "hr": "Croatian", "el": "Greek", "yi": "Yiddish (Hebrew script, right to left)", "cs": "Czech",
    "pl": "Polish", "hy": "Armenian (Eastern)", "rue": "Rusyn (Cyrillic script)", "sq": "Albanian", "mk": "Macedonian",
    "rmy": "Romani (Vlax dialect, Latin script)", "eo": "Esperanto", "la": "Latin (modern Classical Latin)",
}
MODULES = ["gen_carta_docs", "carta_docs_beginner", "carta_docs_power", "carta_docs_alpha2", "carta_docs_alpha4", "carta_docs_cli2", "site_template", "gen_carta_tutorial"]
EXTRA = {"x:not_found": "not found in your documents"}  # texts of the program itself (src/carta.rs)
COAUTHOR = {"uk": "співавтор", "tr": "ortak yazar", "crh": "ortaq müellif", "ru": "соавтор", "sr": "коаутор", "sk": "spoluautor", "bg": "съавтор",
            "hr": "koautor", "el": "συν-συγγραφέας", "yi": "מיטאַוטאָר", "cs": "spoluautor", "pl": "współautor", "hy": "համահեղինակ", "rue": "співавтор",
            "sq": "bashkautor", "mk": "коавтор", "rmy": "kolautori", "eo": "kunaŭtoro", "la": "coauctor"}


def is_langdict(o):
    return isinstance(o, dict) and {"en", "ro", "hu"} <= set(o)


def leaves(v, out):
    if isinstance(v, str):
        out.append(v)
    elif isinstance(v, (list, tuple)):
        for x in v:
            leaves(x, out)


def mirror(v, fn):
    if isinstance(v, str):
        return fn(v)
    if isinstance(v, list):
        return [mirror(x, fn) for x in v]
    if isinstance(v, tuple):
        return tuple(mirror(x, fn) for x in v)
    return v


def walk(o, visit, seen=None):
    """Call visit(dict) for every language table found inside o (dicts, lists, tuples)."""
    seen = set() if seen is None else seen
    if id(o) in seen:
        return
    if isinstance(o, (dict, list, tuple)):
        seen.add(id(o))
    if is_langdict(o):
        visit(o)
        return
    if isinstance(o, dict):
        for x in list(o.values()):
            walk(x, visit, seen)
    elif isinstance(o, (list, tuple)):
        for x in o:
            walk(x, visit, seen)


def load_modules():
    sys.path.insert(0, os.path.join(ROOT, "scripts"))
    import importlib

    return [importlib.import_module(n) for n in MODULES]


def doc_texts(mods):
    """Every English text of the documentation generators, in a stable order, without repeats."""
    found, seen = [], set()

    def visit(d):
        out = []
        leaves(d["en"], out)
        for s in out:
            if s not in seen:
                seen.add(s)
                found.append(s)

    for m in mods:
        for name in sorted(dir(m)):
            if not name.startswith("__"):
                walk(getattr(m, name), visit)
    return found


def ui_texts():
    """key -> English text of the interface, read from assets/carta.html."""
    js = """const fs=require('fs');const s=fs.readFileSync(process.argv[1],'utf8');
const a=s.indexOf('const D={');const b=s.indexOf('\\n};',a);const D=eval('('+s.slice(a+8,b+2)+')');
const o={};for(const k of Object.keys(D))o[k]=D[k].en;process.stdout.write(JSON.stringify(o));"""
    out = subprocess.run(["node", "-e", js, os.path.join(ROOT, "assets", "carta.html")], capture_output=True, text=True, check=True).stdout
    return json.loads(out)


def cli_texts():
    """x:cli_<key> -> English text of the friendly command-line texts (first language of each table in src/tour.rs)."""
    t = open(os.path.join(ROOT, "src", "tour.rs"), encoding="utf-8").read()
    body = t[t.index("fn table") : t.index("pub fn t(")]
    out = {}
    for k, arr in re.findall(r'"(\w+)" => \[\s*((?:"(?:[^"\\]|\\.)*",\s*)+)\]', body):
        first = re.findall(r'"((?:[^"\\]|\\.)*)"', arr)[0]
        out[f"x:cli_{k}"] = json.loads('"' + first + '"')
    return out


def source():
    """id -> English text for everything that has to be translated. ids: u:<key> (interface), d<n> (docs), x:<key>.
    A text that already has an id keeps it; new texts get the next free number."""
    src = {f"u:{k}": v for k, v in ui_texts().items()}
    old = registry()
    nxt = max([int(i[1:]) for i in old.values()] + [-1]) + 1
    for s in doc_texts(load_modules()):
        if s in old:
            src[old[s]] = s
        else:
            src[f"d{nxt:04d}"] = s
            nxt += 1
    src.update(EXTRA)
    src.update(cli_texts())
    return src


# ---------------------------------------------------------------- using the translations


def tm(lang):
    p = os.path.join(I18N, f"{lang}.json")
    return json.load(open(p, encoding="utf-8")) if os.path.exists(p) else {}


def registry():
    """English text of the docs -> id, from i18n/source.json (the ids stay fixed once given)."""
    p = os.path.join(I18N, "source.json")
    if not os.path.exists(p):
        return {}
    return {v: k for k, v in json.load(open(p, encoding="utf-8")).items() if k.startswith("d")}


def localize_links(text, lang):
    """Point links to CHAT-HISTORY.md / CONTEXT-PACKS.md at the translated file when there is one."""
    for name in ("CHAT-HISTORY", "CONTEXT-PACKS"):
        if os.path.exists(os.path.join(ROOT, "docs", f"{name}.{lang}.md")):
            text = text.replace(f"{name}.md", f"{name}.{lang}.md")
    return text


def extend(mods, langs=NEW):
    """Add the added languages to every language table of the given modules, in place. A text that has
    no translation yet stays in English (so that nothing is ever missing)."""
    ids = registry()
    mem = {l: tm(l) for l in langs}

    def visit(d):
        for l in langs:
            if l in d:
                continue
            t = mem[l]
            d[l] = mirror(d["en"], lambda s, t=t, l=l: localize_links(t.get(ids.get(s, ""), s), l))

    for m in mods:
        for name in dir(m):
            if not name.startswith("__"):
                walk(getattr(m, name), visit)


# ---------------------------------------------------------------- checking a translation

TOKEN = re.compile(r"`[^`\n]*`|\{[^{}\n]*\}|%[sd]|</?[a-zA-Z][^<>]*>|https?://[^\s)\]\"'<>]+|\[illegible\]|\[S\d*\]|\$\{[^}]*\}")


def tokens(s):
    return sorted(TOKEN.findall(s)) + ["[?"] * s.count("[?")


def check_pair(src, tr):
    """Problems of one translation (empty list = fine)."""
    bad = []
    if not isinstance(tr, str) or not tr.strip():
        return ["empty"]
    # backtick spans hold commands and file names; a translation may translate words inside other tokens
    # only where the source had none, so tokens must match one for one (except spans with words)
    a = [t for t in tokens(src) if not (t.startswith("`") and re.search(r"[^\x00-\x7f]|\s", t))]
    b = [t for t in tokens(tr) if not (t.startswith("`") and re.search(r"\s", t))]
    for t in set(a):
        if a.count(t) != b.count(t):
            bad.append(f"token {t!r}: {a.count(t)} in English, {b.count(t)} here")
    if src.count("**") != tr.count("**"):
        bad.append("number of ** differs")
    if src.count("\n") != tr.count("\n"):
        bad.append("number of line breaks differs")
    return bad


def cmd_extract():
    os.makedirs(I18N, exist_ok=True)
    src = source()
    json.dump(src, open(os.path.join(I18N, "source.json"), "w", encoding="utf-8"), ensure_ascii=False, indent=0, sort_keys=True)
    ids = sorted(src)
    n = 70
    for lang in NEW:
        d = os.path.join(I18N, "work", lang)
        os.makedirs(d, exist_ok=True)
        for k in range(0, len(ids), n):
            chunk = {i: src[i] for i in ids[k : k + n]}
            json.dump(chunk, open(os.path.join(d, f"in_{k // n:02d}.json"), "w", encoding="utf-8"), ensure_ascii=False, indent=1)
    print(f"{len(src)} texts, {(len(ids) + n - 1) // n} chunks per language, {len(NEW)} languages")


def cmd_check(lang):
    src = json.load(open(os.path.join(I18N, "source.json"), encoding="utf-8"))
    d = os.path.join(I18N, "work", lang)
    out = {}
    for f in sorted(os.listdir(d)) if os.path.isdir(d) else []:
        if f.startswith("out_") and f.endswith(".json"):
            out.update(json.load(open(os.path.join(d, f), encoding="utf-8")))
    problems = []
    for i, s in src.items():
        if i not in out:
            problems.append(f"{i}: missing")
        else:
            for p in check_pair(s, out[i]):
                problems.append(f"{i}: {p}  | EN: {s[:70]!r} | {lang}: {str(out[i])[:70]!r}")
    # translations of texts that no longer exist are simply left out of the merged file
    if not problems:
        json.dump({i: out[i] for i in sorted(src)}, open(os.path.join(I18N, f"{lang}.json"), "w", encoding="utf-8"), ensure_ascii=False, indent=0)
    print(f"{lang}: {len(out)}/{len(src)} translated, {len(problems)} problem(s)")
    for p in problems[:60]:
        print("  ", p)
    return not problems


def cmd_checkfile(lang, name):
    """Checks i18n/work/<lang>/out_<name>.json against <name>_in.json (same ids, same tokens). Used for one-off
    batches, also for the 8 hand-written languages, whose texts are then merged by hand."""
    d = os.path.join(I18N, "work", lang)
    src = json.load(open(os.path.join(d, f"{name}_in.json"), encoding="utf-8"))
    try:
        out = json.load(open(os.path.join(d, f"out_{name}.json"), encoding="utf-8"))
    except Exception as e:
        print(f"{lang}: out_{name}.json cannot be read: {e}")
        return False
    problems = [f"{i}: missing" for i in src if i not in out]
    problems += [f"{i}: not in the input" for i in out if i not in src]
    for i, s in src.items():
        if i in out:
            if not isinstance(out[i], str) or not out[i].strip():
                problems.append(f"{i}: empty")
                continue
            for p in check_pair(s, out[i]):
                problems.append(f"{i}: {p}  | EN: {s[:70]!r} | {lang}: {str(out[i])[:70]!r}")
    print(f"{lang}: {len(out)}/{len(src)} translated, {len(problems)} problem(s)")
    for p in problems[:60]:
        print("  ", p)
    return not problems


def cmd_status():
    src = json.load(open(os.path.join(I18N, "source.json"), encoding="utf-8"))
    for l in NEW:
        t = tm(l)
        print(l, f"{len(t)}/{len(src)}", "complete" if len(t) == len(src) else "INCOMPLETE")


if __name__ == "__main__":
    a = sys.argv[1:]
    if a[:1] == ["extract"]:
        cmd_extract()
    elif a[:1] == ["check"] and len(a) == 2:
        ok = all([cmd_check(l) for l in (NEW if a[1] == "all" else [a[1]])])
        sys.exit(0 if ok else 1)
    elif a[:1] == ["checkfile"] and len(a) == 3:
        sys.exit(0 if cmd_checkfile(a[1], a[2]) else 1)
    elif a[:1] == ["status"]:
        cmd_status()
    else:
        sys.exit(__doc__)

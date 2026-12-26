<p align="center"><img src="assets/cartacolibri-logo.png" width="320" alt="CartaColibri — Local AI Library"></p>

<p align="center"><b>Your documents, searchable and explained — 100 % local.</b></p>

<p align="center"><b>English</b> · <a href="docs/cartacolibri/README.ro.md">Română</a> · <a href="docs/cartacolibri/README.fr.md">Français</a> · <a href="docs/cartacolibri/README.it.md">Italiano</a> · <a href="docs/cartacolibri/README.es.md">Español</a> · <a href="docs/cartacolibri/README.pt.md">Português</a> · <a href="docs/cartacolibri/README.de.md">Deutsch</a> · <a href="docs/cartacolibri/README.hu.md">Magyar</a> · <a href="docs/cartacolibri/README.uk.md">Українська</a> · <a href="docs/cartacolibri/README.tr.md">Türkçe</a> · <a href="docs/cartacolibri/README.crh.md">Qırımtatarca</a> · <a href="docs/cartacolibri/README.ru.md">Русский</a> · <a href="docs/cartacolibri/README.sr.md">Српски</a> · <a href="docs/cartacolibri/README.sk.md">Slovenčina</a> · <a href="docs/cartacolibri/README.bg.md">Български</a> · <a href="docs/cartacolibri/README.hr.md">Hrvatski</a> · <a href="docs/cartacolibri/README.el.md">Ελληνικά</a> · <a href="docs/cartacolibri/README.yi.md">ייִדיש</a> · <a href="docs/cartacolibri/README.cs.md">Čeština</a> · <a href="docs/cartacolibri/README.pl.md">Polski</a> · <a href="docs/cartacolibri/README.hy.md">Հայերեն</a> · <a href="docs/cartacolibri/README.rue.md">Русиньскый</a> · <a href="docs/cartacolibri/README.sq.md">Shqip</a> · <a href="docs/cartacolibri/README.mk.md">Македонски</a> · <a href="docs/cartacolibri/README.rmy.md">Romani (Vlax)</a> · <a href="docs/cartacolibri/README.eo.md">Esperanto</a> · <a href="docs/cartacolibri/README.la.md">Latina</a></p>

CartaColibri is a local AI library built on the Colibrì engine. It indexes the folders you choose, lets you search them in a flash, and then asks a local language model to summarize, extract data from, or synthesize groups of your files — always citing the source file. Nothing leaves your computer, and your originals are never modified.

## Your first 5 minutes

No experience needed. Three steps and you will have searched and summarized your own files.

1. **Start it.** Unzip the portable zip and run the launcher, or type `cartacolibri start` in a terminal. Your browser shows the local page, `http://127.0.0.1:8765/`.
2. **Add a folder.** On the page open **Library**, type a folder path such as `~/Documents` and click **Add folder**. The first indexing of a big folder can take a few minutes. Your files are only read, never changed.
3. **Search, then ask.** Open **RAG-fetch**, search a word, tick a few files and create a group. Then open **RAG-CARTA**, choose **Summarize** and click **Run**. No AI model installed yet? Tick **Offline mode (no model)** and try anyway.

Prefer the terminal? The same three steps:

```bash
cartacolibri start                 # step 1 - leave this window open (use a second one for the rest)
cartacolibri add ~/Documents       # step 2
cartacolibri group set Demo ~/Documents
cartacolibri summarize "main points" --group Demo --mock   # step 3 - --mock = no AI model needed
```

## What it does

- **Library** — every local document with its location; add or remove folders, upload files, view them, optionally save OCR text.
- **RAG-fetch** — DocFetcher-style incremental full-text index (words, “phrases”, prefix*, AND/OR/NOT, filters by type, size, location) and reusable **groups** of files.
- **RAG-CARTA** — three local tasks over a group: **summarize**, **extract** (table or JSON, “NOT FOUND” instead of guesses), **synthesize** (themes, shared points, contradictions). Every answer cites [S1], [S2]… and lists its sources.
- **Private by design** — no cloud, no telemetry; originals are only read. 27 languages: EN, RO, FR, IT, ES, PT, DE, HU, UK, TR, CRH, RU, SR, SK, BG, HR, EL, YI, CS, PL, HY, RUE, SQ, MK, RMY, EO, LA.
- **web-grab** — a small Rust browser (clean-room) with tabs that knows your library: a badge when a page is already saved (and when it has changed), related documents while you browse, one-click save, questions to your local Colibrì about a page — or across all open tabs, with citations. A command and a bookmarklet cover other browsers. Also: 🖍 highlights stored with the page, 👁 watched pages with a diff of what changed (`cartacolibri webwatch`), an HTML snapshot of each save, an opt-in searchable history (`cartacolibri history on`), 🗂📝📊 summarize or extract across tabs, and `?question` in the address bar to ask your whole library.

## Power features

- **Find** — a live progress bar while indexing; “did you mean…?” for typos, with suggestion chips when nothing matches; duplicates listed, and a plain reason for every skipped file. Type filters right in the box (`ext:pdf`, `path:`, `size:>1mb`, `after:`/`before:` dates, `re:` regular expressions), tick **Smart search** to add related words, and see how many hits each file type has.
- **Organize** — tags, a star and a private note on every document; they survive re-indexing. See related documents, what you opened recently and most often, and save searches as smart collections.
- **14 tasks** — compare, timeline, glossary, outline, actions, FAQ, flashcards, quiz, translate, explain, contradictions, plus summarize, extract and synthesize. Tick **verify citations** to flag sentences the sources do not back, and pick the answer language.
- **Chat** — ask follow-up questions across your whole library or one group. Answers cite their sources, or honestly say “not found in your documents” instead of guessing. Each answer shows a **Grounding** score and flags sentences or numbers the sources do not back. Tick “Each question on its own” for no memory, or limit the documents to a time range.
- **Share and safeguard** — export a group, tag or search as Markdown, CSV, JSON or zip, with citations; a Stats view with charts and a timeline; a one-file Backup with checksums; Check/Repair for the index.
- **Bring things in** — import browser bookmarks, an Obsidian folder, Zotero/BibTeX, Pocket/Raindrop CSV or Evernote exports, and follow RSS/Atom feeds (OPML in and out): they become searchable notes. Email, calendar, subtitles and notebooks are indexed too.
- **Insight** — “Conflicts” (same sentence, different number or date), “Topic map” (bubbles), “What's new” since a date, “Compare 2” documents, “Names & numbers” (emails, links, amounts, dates, phones), “Dossier” on a name, and “Fact-check my text” against your library.
- **Automate and connect** — `digest` re-runs a saved search and reports only what is new (repeat, append to a file, summarize, or save an e-mail file); `mcp` lets other AI apps search, read, ask, fact-check and look up dossiers in your library, read-only.
- **Copies and dates** — “Duplicates” (documents that are copies or near-copies, with how alike they are) and “Chronology” (every dated sentence in time order).
- **More analyses** — the exam of the library, what is missing, the answer ladder, the night shift, receipts, standing questions, the devil’s advocate, search in all languages, handwriting corrections and lending between libraries; plus the thread of each document and “Show on the page” for passages cited from scans.

## New in 0.2.0-alpha.15

- **The exam of the library** — CartaColibri now grades itself on your documents. `cartacolibri exam` (or “More analyses” → “Exam of the library”) makes questions from sentences of your own files, so the document that must come back is known, and tells you how often each search mode finds it, with a grade from 1 to 10 and advice. It measures search; it does not judge whether a model’s wording is true.
- **What is missing** — `gaps` lists, without any AI, what your library does not have: documents that are mentioned but absent (“Annex 3”, “nr. 412/2025”), holes in numbered file names (inv-101, inv-102, inv-104 → 103 is missing) and months with no document in an otherwise steady flow.
- **The answer ladder** — A question now climbs only as far as it has to. `ladder` answers first offline, at once, with no model; the model is asked only when that answer does not cover the question. You see which rung answered and how long each took.
- **The night shift** — `night run` makes a card for every new document while you do not need the computer: a summary, the questions it answers, dates, amounts and contacts. By day, `night ask` (or “Night shift” in the page) answers from the cards at once, and the slow model is needed only for what the cards do not cover.
- **Receipts for answers** — Every answer can be saved as a receipt: the question, the cited passages and a SHA-256 checksum of every source file. `receipt check` tells anyone who has the same files — with no AI and no library — whether the files are unchanged and each passage really stands in its file. A receipt shows that an answer fits certain files; it is not a signature and does not prove who made it.
- **Standing questions** — Save a question, not a search. `standing run` answers it again after new documents arrive and reports only what changed in the answer: the sentences that are new, those that are gone, and the documents that are new among its sources.
- **The devil’s advocate** — Write a statement and `devil` lists what in your library supports it and what speaks against it — a sentence about the same thing with a different number or a negation — and how many independent documents each side has. No model is used. It is a list of places to read, not a verdict.
- **Ask in one language, find in all** — `xsearch` translates your question, with your own engine, into the languages your documents are written in and searches each version; every result says which language found it, and the passages stay in their original. You can type the translations yourself (`--tr`), so it also works with no engine.
- **Citations to the millimetre** — For a passage cited from a scan or a photo, “Show on the page” draws rectangles on the picture exactly where the passage stands; for a PDF with a text layer it gives the page. On the command line: `locate`. Pictures need tesseract, PDF files need poppler.
- **Your handwriting, learned from corrections** — When a handwritten word was read wrongly, record it with `hand correct WRONG RIGHT` (or “Handwriting corrections”). The right spelling is given to the model for the next pages of the same writer, and the same misreading is put right afterwards. Each writer can have a profile of their own. Nothing is trained and nothing leaves the computer.
- **The thread of a document** — `trail PATH` (or “Thread of the document” in the viewer) shows how a document came in and what happened to it since: uploaded, saved from the web, arrived from LegatorOCR, indexed, renamed, cited in an answer. Steps that are only worked out from the file’s place or name are marked as guesses.
- **Lending between libraries** — With `lend serve`, another CartaColibri on your network can put a question to your library using `borrow`. Your library looks up the passages and they wait for you; only the ones you approve are handed over — a file name and the text, never a file or a folder path. It is off until you start it, needs your token, and uses plain HTTP: use it on a network you trust.

## New in 0.2.0-alpha.3 to alpha.14

- **Filters right in the search box** — Type `ext:pdf`, `path:contracts`, `size:>1mb`, `after:2025-01`, `before:2025-06-30` or `re:INV-\d+` (a regular expression) next to your words and the results narrow down. They work in the web page, on the command line and through the API.
- **Smart search** — Tick “Smart search” and your local AI adds a few synonyms and related words (as a plain OR, so exact matches still rank first). The extra words are shown under the box. With no engine running, you simply get the normal search.
- **Single-question chat** — Tick “Each question on its own” and the chat forgets earlier questions: every answer comes only from your documents, with its sources.
- **An MCP server for other AI apps** — `cartacolibri mcp` lets other AI applications search your library, read a document and ask questions about it through the Model Context Protocol. It is read-only, runs on your computer and only reaches documents that search has returned.
- **A digest of what is new** — `cartacolibri digest NAME` re-runs a saved search and reports only the documents that appeared since last time. Add `--every 60` to repeat hourly, `--out report.md` to append to a file and `--summarize` to get a short summary from your local AI.
- **Know how far to trust an answer** — Every chat answer now shows a “Grounding” score: how much of each sentence is really found in the sources it cites, with sentences to double-check and numbers that appear in no source.
- **Compare two documents, and see every name and number** — Tick two documents and press “Compare 2” to see, sentence by sentence, what differs between two versions. “Names & numbers” lists every email, link, money amount, date and phone number across your library, and where it appears. On the command line: `compare` and `entities`.
- **Spot contradictions, see the map of topics, track what changed** — “Conflicts” lists sentences in different documents that agree except for a number or a date (500 vs 550). “Topic map” groups your documents by what they are about. “What's new” lists what changed since a date. On the command line: `conflicts`, `topics`, `changes --since`.
- **Fact-check your own text against your library** — Paste a draft into “Fact-check my text” and every sentence is marked supported, partly supported, numbers differ or not found, with the best evidence from your documents. “Dossier” gathers everything your library says about a name or term, with its dates and amounts. Other AI apps get both through the MCP server.
- **Ask about a time range, and get digests by e-mail file** — In the chat, pick “Documents from … to …” and the answer comes only from documents modified in that period (CLI: `chat --since --until`). The topic map is now a picture of bubbles you can click. `digest --mail-to you@example.org` also saves each report as an e-mail file in the outbox folder; add `--sendmail` to hand it to your computer's own mail program. Nothing else leaves your computer.
- **Connect the chat services you know, and compare them** — `cartacolibri providers` lists Ollama, LM Studio, openset-llm, Locally Uncensored, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude and Meta; `--provider NAME:MODEL` uses one on chat and tasks, and `versus` asks several the same question over the same passages. Cloud services need `--allow-cloud` and a key, because your passages are sent to them.
- **Chat history, and a button to the web-grab browser** — Under the chat there is now a list of your past conversations: search them, open one to read it and carry on where you stopped, delete one or all. They are kept only in your browser. In “Bring things in” a new button opens the web-grab browser on the same library. You can also save the whole history as one file and import it back; it is the same open format Colibri Companion uses ([docs/CHAT-HISTORY.md](docs/CHAT-HISTORY.md)).
- **OCR with LegatorOCR, “Delete selected”, readable skip reasons** — Scans and photos can now be read through LegatorOCR, the same program Colibri Companion uses (tesseract still works). A new “Delete selected” button, `cartacolibri forget` and a ✕ beside skipped files take them out of the library for good, without touching the files. The reasons a file was skipped now appear in your language, and the 80 MB size limit can be raised with CARTACOLIBRI_MAX_FILE_MB.
- **Find copies, and read your library as a timeline** — “Duplicates” lists documents that are copies or near-copies of each other, with how alike they are. “Chronology” puts every dated sentence of your library in time order, with the document it comes from. On the command line: `dupes`, `chronology`.
- **Search by meaning, measure your search, more formats** — `embed` prepares meaning search with your local engine’s embedding model; `search --mode hybrid` then finds texts that use other words than your question, and `eval` measures how well each mode finds what you expect. New formats: tar and tar.gz, OpenDocument sheets and slides, macro-enabled Office files, and old doc, xls and ppt through antiword, catdoc or LibreOffice. Whole-library tools (names and numbers, copies, conflicts, topics) went from minutes to under a second on 20,000 documents, and filters now see the whole library.
- **Buttons that tell the truth, and no more 10-minute cut-off** — “Open the web-grab browser” now checks that the browser really opened and, if it did not, shows the reason it gave. A new “Open LegatorOCR” button next to the OCR options opens the LegatorOCR window. A long task or chat (a big model on a big group can take many minutes) is no longer stopped by the page after 10 minutes with “The operation was aborted”: only the engine’s own limit counts, and a timer shows how long it has been running.
- **LegatorOCR finds its way, and reads wide scans whole** — CartaColibri now looks for LegatorOCR beside itself, in an `App` folder and in the folders of an unpacked download, and notices a copy you add without restarting. Wide JPG scans are no longer cut in two, so no lines are lost, and scanned PDFs are read by OCR even when poppler is installed. “Open LegatorOCR” also makes a `from-legatorocr` folder that belongs to your library: save a PDF or text there and it joins the library at the next index.
- **Save from LegatorOCR straight into your library** — When LegatorOCR is opened from CartaColibri, its File menu now offers “Save PDF to the CartaColibri library”. The PDF goes into the `from-legatorocr` folder of your library without a file dialog (an existing name gets -2, -3, … so nothing is replaced) and is indexed with the rest. This needs a LegatorOCR build that contains the new menu item; older ones still work, you just save into that folder by hand.
- **Sort the library and the results by any column** — Click a column heading in the library list or in the search results to sort: name A to Z, type, size (biggest first) or location. A second click reverses the order, a third restores the original order (for results: by relevance). The arrow in the heading shows the direction, the headings work with the keyboard (Tab, then Enter or Space) and screen readers announce the order.
- **What LegatorOCR saves joins the library by itself, and you can rename documents** — Files saved by LegatorOCR into the library's `from-legatorocr` folder are now picked up automatically: within a few seconds of the file being complete, it is indexed and appears in the list, and a message says how many arrived. No need to press “Update index”. A new Rename button next to Delete selected renames the file itself in its own folder (the extension is kept, a name already taken is refused) and the library entry and any group that lists it follow, so nothing is indexed again.
- **Read handwritten letters and keep only the events** — Switch on “Read handwriting” (in the side panel, or `--handwriting`, or `CARTACOLIBRI_HANDWRITING=1`) and photos or scans of handwritten letters are sent to your own AI engine, which looks at the picture and writes the text down; that text is indexed and searchable like any document. If the model cannot see pictures, the ordinary OCR is used. A new task, Letters: events only (`cartacolibri task letters`), then writes a summary that keeps only what happened — who, what, when, where — and leaves out greetings, feelings and opinions; a word the model could not read stays [illegible] and is never guessed. The model is the first one your engine lists, or `COLI_VISION_MODEL`. To read as well as possible, the picture is first straightened and its shadows evened out, tall pages are cut into overlapping strips, every page is read twice (enhanced and plain) and the two readings are compared word by word; doubtful words are marked [?word], and names, numbers and dates are never guessed. The best vision model your engine lists is chosen by itself, a list of names and places in `handwriting-words.txt` (one per line, in the CartaColibri data folder) helps the model spell them, `COLI_HANDWRITING_LANG` tells it the language, and every reading is kept so a page is never read twice. TIFF and BMP pictures work too, and `COLI_HANDWRITING_QUALITY=fast` trades care for speed. The pictures go only to an engine on this computer or your local network (anywhere else needs `COLI_ALLOW_CLOUD=1`), a blank page is never sent to the model, and a page that fails halfway resumes where it stopped.
- **Handwriting: crooked, upside-down and lined pages read better** — A page photographed at a slant is straightened first, the ruled lines of a notebook are taken out, and desk and empty margins are cropped, so the writing fills the picture. If the first strip does not read like language, the page is tried turned by a quarter, a half and three quarters and the best position is kept: a photo taken sideways or a scan fed upside down no longer comes back as nonsense. Tall pages are cut between the lines of text, never through one, and the readings of each strip are compared on their own, so a long page is checked line by line. Names from `handwriting-words.txt` are put back to your spelling when the reading wrote them without diacritics or one letter off, Romanian ș and ț always come out with the comma (never the cedilla), the model’s chatter, endless repetition and invisible characters are removed, and the prompt now knows the script and old spelling of the language (Kurrent for German, older Romanian). For the most careful reading set `COLI_HANDWRITING_QUALITY=max`: a third, high-contrast reading, each of the three asked in a different way (letter by letter, digits and dates first), and a vote.
- **Side buttons for LegatorOCR, chat history and library backup; faster with big libraries** — Three new buttons in the side bar: “Open LegatorOCR” (moved there from the library panel), “Chat history” (opens the chat at your past conversations) and “Library backup”. The backup window downloads a backup and can now also put one back: choose the zip, it is checked at once and restored the next time CartaColibri starts; until then you can cancel. A library with thousands of documents opens faster: the list builds the first 300 rows and adds more as you scroll, and the two pictures of the page are much smaller.

## New in 0.2.0-alpha.2

- **The engine address just works** — `http://127.0.0.1:8000` and `http://127.0.0.1:8000/v1` are both fine. CartaColibri reads the model list from `/v1/models`, picks the loaded model by itself and no longer needs a `/health` page. That fixes the “AI engine not running (404)” message.
- **It finds your AI by itself** — CartaColibri looks for a running engine on this computer: Colibri Companion’s own settings, a discovery file, then the usual local ports (8000, 8080, 11434, 1234, 8001, 5000). Only loopback addresses are ever probed. Open ⚙ to see what was found, or press “Start Colibri Companion”.
- **Live status and speed** — The header shows the running model and whether it was found automatically, refreshed every few seconds. Under each answer you see the tokens used and the speed; below 3 tokens/s you get a hint to pick a smaller model. Requests go to the engine one at a time.
- **Web pages from the import dialog** — In “Bring things in” the news feeds gave way to web-grab: paste an address and save the page as one self-contained HTML or MHTML file in your library. Feeds are still there, folded away.
- **Three buttons in the web-grab browser** — “Save to folder” keeps the text copy in your library, “Grab website HTML” saves the page (Shift+click for MHTML), “PDF” prints it to PDF. PDF is silent on Linux; on Windows and macOS the print dialog opens and you choose “Save as PDF”.
- **Saved pages are searchable** — `.mhtml` and `.html` files are indexed with the right character set, so a saved page is found like any document. Pieces of a page that live on private addresses are never fetched or linked.

## Quick start

Build it (or grab the portable zip) and start the local page. For the AI tasks also run the Colibrì engine with a model that fits your RAM (see its docs):

```bash
git clone https://github.com/chiuta/CartaColibri
cd CartaColibri
cargo build --release                       # Rust 1.90+, or use the portable zip
./target/release/cartacolibri serve         # then open http://127.0.0.1:8765/
coli web --model ~/colibri-models/<model>   # Colibrì engine, only for the AI tasks
```

Or use the command line, with no model needed to try it (`--mock` is an offline fallback):

```bash
cartacolibri add ~/Documents
cartacolibri search "contract*" --ext pdf,docx
cartacolibri group set Contracts ~/Documents/contracts
cartacolibri synthesize "payment terms" --group Contracts --save --mock
cartacolibri grab https://example.org/article      # web-grab (command line)
cartacolibri-browser https://example.org           # web-grab (browser)
```

## More commands

| Command | What it does |
|---|---|
| `start [--folder F] [--port N] [--no-open] [--no-serve]` | Guided start: pick a folder, index it, open the web page. |
| `doctor` | Checks the engine, OCR, PDF tools, disk and port, and prints the exact fix for each problem. |
| `add FOLDER`, `remove FOLDER`, `folders`, `index [FOLDER]`, `problems` | Register or forget a folder (files are never touched), list folders, re-index, and list files that could not be read. |
| `watch [--interval S]` | Keeps the index current: re-scans the folders every S seconds. |
| `search QUERY [--ext pdf,txt] [--min-kb N] [--max-kb N] [--path P] [--group G] [--mode bm25\|semantic\|hybrid] [--json]` | Searches the library. Words, "phrases", prefix*, AND/OR/NOT, and filters right in the query: `ext:pdf` `path:contracts` `size:>1mb` `after:2025-01` `before:2025-06-30` `re:INV-\d+`. |
| `list [--group G] [--json]`, `group set/list/show/rm/from-search` | Lists documents; groups are named sets of documents you can search or ask about. |
| `summarize`, `extract`, `synthesize` (same options as `task`, with `--fields`) | Shortcuts for the three main tasks: summarize each document, extract fields, or combine several into one answer. |
| `grab URL`, `bookmarklet` | Saves a web page into the library (HTML, MHTML or PDF); the bookmarklet does it from any browser. |
| `serve [--port N] [--url ENGINE]` | Starts the web page on this computer (http://127.0.0.1:PORT). |
| `completions bash\|zsh\|fish\|powershell`, `import-json FILE` | Prints a tab-completion script for your shell; re-imports tags, stars, notes and groups exported as JSON. |
| `task NAME [request] --group G \| --tag T \| --query Q [--mock] [--verify] [--lang xx] [--save md\|html\|txt]` | the 14 tasks (compare, timeline, glossary, outline, actions, faq, flashcards, quiz, translate, explain, contradictions, summarize, extract, synthesize); `--verify` marks sentences whose `[S#]` the text does not back |
| `chat [--group G] [--since DATE] [--until DATE] [--lang xx] [--fallback]` | multi-turn questions over your library; answers are cited, or say “not found in your documents” |
| `tag add/rm/list/show`, `star [--off]`, `note` | your own organization, kept across re-indexing |
| `saved add/list/run/rm` | saved searches / smart collections |
| `recent`, `related PATH` | what you opened lately; similar documents |
| `export [--saved NAME] --format md\|csv\|json\|zip` | share a group, tag or saved search with citations |
| `backup OUT [--index]`, `backup-check ZIP`, `restore ZIP` | one-file backup with checksums; check it; restore it |
| `verify [--repair]` | check the index; with `--repair`, rebuild it from your files |
| `stats`, `timeline` | numbers about your library; documents by month |
| `import PATH` | bookmarks `.html`, Obsidian folder, `.bib`, Pocket/Raindrop `.csv`, Evernote `.enex` |
| `feeds add/list/rm/poll`, `feeds opml-import/opml-export` | RSS/Atom subscriptions saved as notes |
| `webwatch`, `history` | watched web pages with a diff; opt-in browsing history |
| `forget PATH… \| --list \| --undo PATH…` | Takes files out of the library for good (same as “Delete selected” in the web page): the files themselves are never touched and a re-index does not bring them back. `--list` shows them, `--undo` lets them in again. |
| `providers [--json]` | Lists the chat services you can connect (Ollama, LM Studio, openset-llm, Locally Uncensored, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude, Meta) and which are ready. Use one with `--provider NAME[:MODEL]` on `chat`, `task`, `summarize`…; cloud ones also need `--allow-cloud` and a key, because your passages are sent to them. |
| `versus "QUESTION" [--providers mock,colibri,ollama:llama3.2,mistral:MODEL…] [--group G] [--lang xx] [--allow-cloud] [--json]` | Asks several models the same question over the same passages and compares them: time, length, citations and how many citations look unsupported, then every answer. |
| `digest NAME [--every MIN] [--out FILE.md] [--summarize] [--all] [--mail-to ADDR [--sendmail]]` | Re-runs a saved search and reports only the documents that are new since last time; repeats, appends to a file, summarizes with your local AI, or saves an e-mail file in the outbox folder. |
| `entities [--kind email\|url\|money\|date\|phone] [--group G] [--json]` | Every e-mail, link, money amount, date and phone number your documents mention, with the documents they appear in. |
| `compare A B [--json]` | Compares two documents sentence by sentence: how alike they are and what is only in one of them (A and B are paths or their endings). |
| `conflicts [--group G] [--json]` | Pairs of sentences in different documents that agree except for a number or a date (500 vs 550): candidates to check, not verdicts. |
| `dupes [--group G] [--min 0.6] [--json]` | Finds documents that are copies or near-copies of each other (exports, drafts, the same file saved twice), with how alike they are and how much of the smaller one is inside the other. |
| `chronology [--group G] [--limit N] [--json]` | Every dated sentence of the library in time order, with the document it comes from (dates as 2025-03-12, 12.03.2025 or 12/03/2025, day first; or with a month name in any of the 8 languages: 12 March 2025, 12 martie 2025). The monthly document count is `timeline`. |
| `embed [--embed-model M] [--batch 32] [--limit N] [--reset] [--mock] [--json]` | Prepares meaning search: your local engine's embedding model turns each passage into a vector stored in the library's own index. Incremental (only new or changed passages), restartable (`--limit`), and nothing leaves your machine. Then `search --mode semantic` or `--mode hybrid` (words and meaning fused) finds texts that use other words than your question. |
| `eval FILE [--modes bm25,semantic,hybrid] [--json]` | Measures how well search finds what you expect. FILE has one question per line with the expected files (`question<TAB>file1,file2`) or is JSON (`[{"q": "...", "expect": ["lease.txt"]}]`). Prints hit@1, hit@5, hit@10 and MRR for each mode, and the questions that were not found. |
| `topics [--json]` | Groups the documents by what they are about (their most characteristic words). |
| `dossier TERM [--json]` | Everything the library says about a name or term: passages per document, plus the dates and amounts found in them. |
| `changes --since DATE [--json]` | Documents modified since a date (YYYY, YYYY-MM or YYYY-MM-DD), newest first. |
| `factcheck FILE\|- [--json]` | Checks a text of yours against the library: every sentence is marked supported, partial, numbers differ or not found, with the best evidence. |
| `mcp [--url ENGINE] [--mock]` | MCP server over stdio so other AI apps can search, read, ask, fact-check and look up dossiers in your library (read-only). |
| `exam [--n 40] [--group G] [--modes bm25,semantic,hybrid] [--answers N] [--json]` | The library’s own exam: questions made from sentences of your documents grade every search mode, with a grade from 1 to 10 and advice. `--answers N` also puts N questions to the chat and reports how well the answers are grounded. |
| `gaps [--group G] [--json]` | What is missing, without AI: documents mentioned but absent, holes in numbered file names, months with no document. |
| `ladder "QUESTION" [--small NAME:MODEL]… [--min 60] [--group G] [--lang xx] [--receipt FILE] [--json]` | Answers climbing only as far as needed: offline with no model first, then the `--small` models, then the main one; it says which rung answered. |
| `night status`, `night run [--max N] [--minutes M] [--quick]`, `night show PATH`, `night ask "QUESTION"` | The night shift: a card for every new document (summary, the questions it answers, dates, amounts, contacts); `night ask` answers from the cards at once, with no model. |
| `receipt make "QUESTION" [--out FILE]`, `receipt check FILE [--root DIR] [--json]` | A receipt holds the question, the cited passages and a SHA-256 checksum of every source file; `receipt check` verifies it with no AI and no library. It is not a signature. |
| `standing add NAME "QUESTION"`, `standing list`, `standing rm NAME`, `standing run [NAME] [--every MIN] [--json]` | Standing questions: `run` answers them again and reports only what changed in the answer. |
| `devil "STATEMENT" [--group G] [--json]` | The devil’s advocate: what supports a statement and what speaks against it (another number, a negation), with the independent documents on each side. No model; not a verdict. |
| `xsearch "QUESTION" [--langs hu,de] [--tr "hu: …; de: …"] [--gloss] [--group G] [--json]` | Ask in one language, find in all: the question is searched in every language of your documents, translated by your engine or by you (`--tr`); `--gloss` translates the passages found. |
| `locate PATH "PASSAGE" [--json]` | Where on the page a passage stands: the page and one rectangle per line. Pictures need tesseract, PDF files with a text layer need poppler. |
| `hand correct WRONG RIGHT [--hand NAME]`, `hand assign PATH NAME`, `hand forget WRONG`, `hand list`, `hand reread PATH` | Handwriting profiles: a corrected word is used for the next pages of the same writer; `reread` has a document read again at the next `index`. |
| `trail PATH [--json]` | The thread of a document: how it came in and what happened to it since; worked-out steps are marked as guesses. |
| `lend serve [--port 8766] [--bind 127.0.0.1]`, `lend token`, `lend pending`, `lend approve ID [--only 1,3]`, `lend deny ID` | Lets another CartaColibri on your network ask your library; only the passages you approve are handed over, never a file or a folder path. Plain HTTP: use it on a network you trust. |
| `borrow URL "QUESTION" --token TOKEN [--wait 120] [--json]` | Puts a question to another CartaColibri library and waits for the passages its owner approves. |

## How it fits together

Layer 0 — your folders (read-only) → RAG-fetch — index, search, groups → RAG-CARTA — AI tasks through the Colibrì engine.

## Frequently asked questions

**What does “local” mean?**  
Everything runs on your own computer: the page, the search index and the AI model. It works with the network cable unplugged. The only exceptions are web-grab, which fetches the web pages you ask for, and the optional check for a new version (`cartacolibri doctor --check-update`), which runs only when you ask.

**Is my data sent anywhere?**  
No. There is no cloud, no account, no telemetry and no analytics. The only traffic leaving your machine is what you explicitly ask for, such as the web pages web-grab fetches or, with `cartacolibri doctor --check-update`, a request to api.github.com (which sees your IP address) to look for a new version. Details are in “Privacy and safety”.

**Colibrì is not running. Can I still use it?**  
Yes. The Library and searching never need a model. For summarize, extract and synthesize, tick **Offline mode (no model)** (`--mock` on the command line): you get a plain answer built from your files, with citations, but without real AI wording. For real answers, start the Colibrì engine.

**What is Colibrì, and do I need it?**  
[Colibrì](https://github.com/JustVugg/colibri) is a separate local engine that runs the language model. You only need it for the AI answers. Pick a model whose file is smaller than your free RAM, and start with a small one. See Colibrì’s own docs.

**Which files can it read?**  
Text and notes (txt, md, rst, log, csv, json, yaml, html, rtf), PDF, Word, OpenDocument, PowerPoint and Excel files (docx, odt, pptx, xlsx), epub, and, with OCR on, images and scanned PDFs. Also e-mail (eml, mbox), calendars and contacts (ics, vcf), zip, tar and tar.gz archives, OpenDocument sheets and slides (ods, odp), and the old doc, xls and ppt files when antiword, catdoc or LibreOffice is installed.

**What about scans and photos of documents?**  
Turn on OCR (`--ocr`, or `CARTACOLIBRI_OCR=1`). It needs `tesseract` installed on your computer, plus `pdftoppm` for scanned PDFs. The page tells you when tesseract is missing.

**How do I update?**  
Portable version: download the newer zip and unpack it. From source: `git pull`, then `cargo build --release`. Your data in `~/.cartacolibri` stays where it is, and the index refreshes by itself, only for what changed.

**How do I remove everything?**  
Delete the program folder, then delete the state folder `~/.cartacolibri` (or wherever `CARTACOLIBRI_HOME` points). That is all: your own documents were never touched.

**Anything special on Windows or macOS?**  
The portable zip exists for both, but Linux is the best-tested system. The web-grab browser is compiled in CI for Windows and macOS and has never been run by hand there. Windows needs the WebView2 runtime for it. If your system asks you to confirm opening a downloaded program, confirm only if you got it from the project’s page.

**Is it stable?**  
0.2.0 is the first stable release: the core works and is tested, and the automatic checks on GitHub pass on Linux, Windows and macOS. The web-grab browser has still never been run by hand on Windows or macOS. Expect some rough edges, and tell us about them.

**Can it search by meaning, not only by words?**  
Yes, optionally. Run `cartacolibri embed` once: the embedding model of your local engine turns every passage into numbers, stored in your own index file (later only new or changed passages are redone). Then `search --mode hybrid` (or `semantic`) finds a text even when it uses other words than your question. It needs an embedding model in the engine (for Ollama: `ollama pull nomic-embed-text`). Without one, word search works exactly as before. `cartacolibri eval` measures how well each mode finds what you expect.

**What can it not do?**  
It has no agents that act on their own, no web search, no user accounts, no phone app and no sync between computers. Word search is exact, but the insight tools (conflicts, duplicates, chronology, names and numbers) use word and number rules, not understanding: they point to things to check, they are not verdicts. Answers are only as good as the model you run locally. The 8 translations were not checked by native speakers, and the project is young. Mail in .msg and .pst is not read (export it to .eml or .mbox), and audio and video are not transcribed.

**How do tags, stars and notes survive re-indexing?**  
They are not stored in the search index. They live in a small file of their own, `organize.json`, in your `<home>` folder, tied to each document’s path. So **Update index**, a full re-index and even **Check/Repair** (which rebuilds the index) leave them untouched. If you rename or move a file, it counts as a new document, so the tags stay with the old path.

**How do I back up and restore?**  
Open **Stats** and press **Download a backup** (tick the box to include the index), or run `cartacolibri backup my.zip`. It is a single zip with checksums, holding your tags, notes, groups, saved searches and imported notes, never your original documents. `cartacolibri backup-check my.zip` tests it, and `cartacolibri restore my.zip` puts everything back. Keep the zip somewhere other than this computer.

**How do I import bookmarks, Obsidian or Zotero?**  
Click **Bring things in** in the Library, or run `cartacolibri import PATH`. It understands a browser bookmarks export (`.html`), an Obsidian vault folder, a Zotero/BibTeX `.bib` file, Pocket or Raindrop `.csv` files and Evernote `.enex` exports. Each item becomes a small note in your library that you can search, tag and cite. Your originals are only read.

**How do feeds work?**  
In **Bring things in → News feeds**, paste an RSS or Atom address and press **Subscribe**. When you press **Check now** (or run `cartacolibri feeds poll`), new items are saved as notes and indexed, so you can search and ask about them. Nothing runs in the background by itself. You can bring your subscriptions in and out as OPML.

**What does “verify citations” do?**  
After the AI answers, CartaColibri re-reads every sentence. If a sentence has no `[S#]` citation, or the cited source does not actually contain what the sentence says, it is marked `[unsupported]`. It is a quick safety net, not a guarantee: still open the source for anything important.

**Why was a web page refused?**  
web-grab only fetches public pages. Addresses on your own machine or private network (`localhost`, `192.168.x.x`, `10.x.x.x` and the like) are refused, so a web page can never trick it into reading your internal services. If you really want that, for example for your own intranet, start CartaColibri with `CARTACOLIBRI_GRAB_LOCAL=1`.

## When something goes wrong

First try `cartacolibri doctor`: it checks your setup and tells you what to fix.

| Symptom | Likely cause | What to do |
|---|---|---|
| `cartacolibri: command not found` | The program’s folder is not in your PATH. | Run it with its full path, for example `./target/release/cartacolibri`, or use the launcher from the portable zip. |
| The page does not open at `http://127.0.0.1:8765/` | The local page is not running, or the port is taken. | Run `cartacolibri start`. If the port is busy, run `cartacolibri serve --port 8766` and open that address. |
| You do not know what is wrong | Something in the setup is missing. | Run `cartacolibri doctor`: it checks the setup and tells you what to fix. |
| The AI tasks say they cannot reach Colibrì | The Colibrì engine is not running, or listens on another address (default `http://127.0.0.1:8000`). | Start it (`coli web --model ~/colibri-models/<model>`), or pass its address with `--url`. Meanwhile tick **Offline mode (no model)**. |
| New files do not show up in search | The index has not seen them yet. | Click **Update index**, or run `cartacolibri index`. `cartacolibri watch` keeps it current automatically. |
| Some files are listed under “Files skipped” | They are corrupt, protected, unsupported or scans. | Run `cartacolibri problems` to see why. For scans, turn on OCR. |
| Scans and images give no text | OCR is off, or `tesseract` is not installed. | Install `tesseract` (and `pdftoppm` for PDFs) and add `--ocr`, or set `CARTACOLIBRI_OCR=1`. |
| The answer says NOT FOUND | The chosen files do not contain it. This is on purpose: it never guesses. | Check that the right group is selected, rephrase the question, or add the missing files to the group. |
| The web-grab browser does not open | A system component is missing. | Linux: install `libwebkit2gtk-4.1`. Windows: install the WebView2 runtime. Meanwhile `cartacolibri grab URL` works without it. |
| Your own script gets `403 missing X-Colibri-UI header` | This is a safety check, not a bug. | Send the header `X-Colibri-UI: 1` with every call to `/carta/*`. |
| The index looks broken: odd results, missing files, an error about the database | The index file was damaged (for example by a crash or a full disk), or fell out of step with your folders. | Open **Stats**, press **Check the index** and then **Repair the index**, or run `cartacolibri verify --repair`. It rebuilds the index from your files; your tags, notes and groups are kept. |
| A file was skipped because it was “too slow” | Reading it took longer than the time limit (default 120 seconds), usually a huge or damaged PDF or a very large scan. | Raise the limit, for example `CARTACOLIBRI_EXTRACT_TIMEOUT=600`, then **Update index**. Or split / re-export the file. The reason is shown under “Files skipped”. |
| “AI engine not running … (404)” | The address points at something that is not the engine, or no model is loaded. | Open ⚙, press “Find the engine” and choose the address it lists; both `…:8000` and `…:8000/v1` work. Make sure a model is loaded in Colibri Companion. |

## Plain-words glossary

- **Index** — A catalogue of the words inside your files, kept so searches take a blink instead of reading everything again.
- **RAG** — “Retrieval-augmented generation”: first find the relevant passages in your files, then let the AI answer using only those.
- **Citation [S1]** — A marker like [S1] or [S2] in an answer. It points to the source file the sentence came from, so you can check it.
- **Group** — A named list of files (a project, a theme) that you can search or ask about again and again.
- **Gateway** — The small web address (default `http://127.0.0.1:8000`) through which CartaColibri talks to the Colibrì engine.
- **Snapshot** — A saved HTML copy of a web page, made each time you save it with web-grab, so you keep what it said that day.
- **Watch** — Two things: `cartacolibri watch` keeps your index current, and `cartacolibri webwatch` re-fetches pages you follow and shows what changed.

## Privacy and safety

- **Where things are kept.** Everything CartaColibri writes lives in one folder, `<home>`: by default `~/.cartacolibri`, or the folder in `CARTACOLIBRI_HOME`. Inside: `index.sqlite` (the search index), `groups.json`, `library/uploads/` (files you upload), `outputs/` (results you chose to save), `snapshots/` and `web.json` (saved web pages), `highlights.json`, `watch.json`, `settings.json` and `clip.token` (a secret for the bookmarklet: do not share it).
- **Your originals are read-only.** CartaColibri reads your documents and never changes, moves or deletes them.
- **The page is local-only.** The server listens on `127.0.0.1` only, so other computers on your network cannot reach it. It also refuses requests whose address or origin is not local.
- **The `X-Colibri-UI` header.** Every call the page makes to its own server carries this header. A web page you visit in another tab cannot add it, so it cannot make your browser poke the local app behind your back.
- **Nothing leaves `127.0.0.1` except what you ask for.** No telemetry, no analytics, no cloud. web-grab only fetches the addresses you give it (and the pages you chose to watch), and `cartacolibri doctor --check-update` asks api.github.com for the list of releases only when you run it. The presentation site loads nothing from other servers either.
- **History is off by default.** The web-grab browser history only exists if you turn it on (`cartacolibri history on`), stays on your disk, and `cartacolibri history clear` wipes it.

## Honest status

CartaColibri is at version **0.2** (the first stable release): it works, but expect rough edges and keep backups of anything important. Linux is the best-tested platform: the web-grab browser is self-tested there in CI. On **Windows and macOS** the browser is compiled in CI but has **never been run by hand**. The automatic checks on GitHub (CI) pass on Linux, Windows and macOS. Your documents are safe either way, because they are only ever read. Portable downloads for Linux, Windows and macOS are on the GitHub **Releases** page.

## Security

Found a vulnerability? Please report it privately, as described in [SECURITY.md](SECURITY.md); please do not open a public issue first. How the server defends itself (loopback only, the `X-Colibri-UI` header, no private addresses in web-grab, read-only originals) is written down in the [docs/threat-model.md](docs/threat-model.md).

## Licence and credits

CartaColibri is released under the **Apache-2.0 licence**. It is a clean-room Rust implementation: it talks to the [Colibrì](https://github.com/JustVugg/colibri) engine (JustVugg, Apache-2.0) only through its public HTTP gateway and contains none of its code. The index and search layer follows the behaviour described in DocFetcher’s public manual; no DocFetcher code is used. The web-grab browser is built on the operating system’s own webview and contains no Falkon code.

**Alexandru-Ionuț Chiuță** · **Alexandru Dumbrava** (co-author)

## More

[Full documentation](docs/cartacolibri.md) · [Colibrì engine](https://github.com/JustVugg/colibri) · [Contributing](CONTRIBUTING.md) · [📄 Illustrated PDF tutorial](docs/cartacolibri/CartaColibri-Tutorial.en.pdf)

## Calitate și securitate

- `cargo fmt --check`: **ok**.
- Verificări locale rulate la 2026-12-18 (cargo 1.97): `cargo clippy -D warnings` și `cargo test` nu au apucat să se încheie (limită de timp depășită pe o mașină supraîncărcată) — nerulate; `cargo audit` nu este instalat — nerulat.

- Raportarea vulnerabilităților: vezi [SECURITY.md](SECURITY.md) (alexio@trom.tf).
- Dependențele sunt urmărite de Dependabot (`.github/dependabot.yml`); actualizările de versiune majoră sunt excluse automat.
- Licență: Apache-2.0.

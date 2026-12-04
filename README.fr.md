<p align="center"><img src="assets/cartacolibri-logo.png" width="320" alt="CartaColibri — Bibliothèque locale d’IA"></p>

<p align="center"><b>Vos documents, consultables et expliqués — 100 % en local.</b></p>

<p align="center">[English](README.md) · [Română](README.ro.md) · <b>Français</b> · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)</p>

CartaColibri est une bibliothèque locale d’IA construite sur le moteur Colibrì. Elle indexe les dossiers que vous choisissez, vous permet d’y faire des recherches en un éclair, puis demande à un modèle de langage local de résumer, d’en extraire des données ou de synthétiser des groupes de vos fichiers — en citant toujours le fichier source. Rien ne quitte votre ordinateur, et vos originaux ne sont jamais modifiés.

## Vos 5 premières minutes

Aucune expérience requise. Trois étapes et vous aurez cherché dans vos propres fichiers et en aurez fait le résumé.

1. **Lancez-le.** Décompressez le zip portable et exécutez le lanceur, ou tapez `cartacolibri start` dans un terminal. Votre navigateur affiche la page locale, `http://127.0.0.1:8765/`.
2. **Ajoutez un dossier.** Sur la page, ouvrez **Library**, saisissez un chemin de dossier tel que `~/Documents` et cliquez sur **Add folder**. La première indexation d’un gros dossier peut prendre quelques minutes. Vos fichiers sont seulement lus, jamais modifiés.
3. **Cherchez, puis demandez.** Ouvrez **RAG-fetch**, cherchez un mot, cochez quelques fichiers et créez un groupe. Ouvrez ensuite **RAG-CARTA**, choisissez **Summarize** et cliquez sur **Run**. Pas encore de modèle d’IA installé ? Cochez **Offline mode (no model)** et essayez quand même.

Vous préférez le terminal ? Les trois mêmes étapes :

```bash
cartacolibri start                 # step 1 - leave this window open (use a second one for the rest)
cartacolibri add ~/Documents       # step 2
cartacolibri group set Demo ~/Documents
cartacolibri summarize "main points" --group Demo --mock   # step 3 - --mock = no AI model needed
```

## Ce que ça fait

- **Library** — chaque document local avec son emplacement ; ajoutez ou retirez des dossiers, téléversez des fichiers, consultez-les, enregistrez éventuellement le texte OCR.
- **RAG-fetch** — index plein texte incrémental à la DocFetcher (mots, « expressions », préfixe*, AND/OR/NOT, filtres par type, taille, emplacement) et **groupes** de fichiers réutilisables.
- **RAG-CARTA** — trois tâches locales sur un groupe : **résumer**, **extraire** (tableau ou JSON, « NOT FOUND » plutôt que des suppositions), **synthétiser** (thèmes, points communs, contradictions). Chaque réponse cite [S1], [S2]… et liste ses sources.
- **Privé par conception** — pas de cloud, pas de télémétrie ; les originaux sont seulement lus. 27 langues : EN, RO, FR, IT, ES, PT, DE, HU, UK, TR, CRH, RU, SR, SK, BG, HR, EL, YI, CS, PL, HY, RUE, SQ, MK, RMY, EO, LA.
- **web-grab** — un petit navigateur Rust (clean-room) à onglets qui connaît votre bibliothèque : un badge quand une page est déjà enregistrée (et quand elle a changé), des documents liés pendant que vous naviguez, enregistrement en un clic, questions à votre Colibrì local sur une page — ou sur tous les onglets ouverts, avec citations. Une commande et un bookmarklet couvrent les autres navigateurs. Également : 🖍 surlignages conservés avec la page, 👁 pages surveillées avec un diff de ce qui a changé (`cartacolibri webwatch`), un instantané HTML de chaque enregistrement, un historique consultable optionnel (`cartacolibri history on`), 🗂📝📊 résumer ou extraire à travers plusieurs onglets, et `?question` dans la barre d’adresse pour interroger toute votre bibliothèque.

## Fonctions avancées

- **Recherche** — une barre de progression en direct pendant l’indexation ; « vouliez-vous dire… ? » pour les fautes de frappe, avec des suggestions sous forme de pastilles quand rien ne correspond ; doublons listés, et une raison claire pour chaque fichier ignoré. Saisissez des filtres directement dans la zone (`ext:pdf`, `path:`, `size:>1mb`, dates `after:`/`before:`, expressions régulières `re:`), cochez **Smart search** pour ajouter des mots apparentés, et voyez combien de résultats compte chaque type de fichier.
- **Organiser** — étiquettes, une étoile et une note privée sur chaque document ; elles survivent à la réindexation. Consultez les documents liés, ce que vous avez ouvert récemment et le plus souvent, et enregistrez des recherches comme collections intelligentes.
- **14 tâches** — comparer, chronologie, glossaire, plan, actions, FAQ, cartes mémoire, quiz, traduire, expliquer, contradictions, plus résumer, extraire et synthétiser. Cochez **verify citations** pour signaler les phrases que les sources n’étayent pas, et choisissez la langue de la réponse.
- **Chat** — posez des questions de suivi sur toute votre bibliothèque ou sur un seul groupe. Les réponses citent leurs sources, ou disent honnêtement « introuvable dans vos documents » au lieu de deviner. Chaque réponse affiche un score de **Grounding** et signale les phrases ou les nombres que les sources n’étayent pas. Cochez « Each question on its own » pour ne conserver aucune mémoire, ou limitez les documents à une période.
- **Partager et sauvegarder** — exportez un groupe, une étiquette ou une recherche en Markdown, CSV, JSON ou zip, avec citations ; une vue Stats avec graphiques et une frise chronologique ; une sauvegarde (Backup) en un seul fichier avec sommes de contrôle ; Check/Repair pour l’index.
- **Faire entrer des contenus** — importez les marque-pages du navigateur, un dossier Obsidian, Zotero/BibTeX, des CSV Pocket/Raindrop ou des exports Evernote, et suivez des flux RSS/Atom (OPML en entrée et en sortie) : ils deviennent des notes consultables. Les e-mails, calendriers, sous-titres et carnets (notebooks) sont également indexés.
- **Analyse** — « Conflicts » (même phrase, nombre ou date différent), « Topic map » (bulles), « What's new » depuis une date, « Compare 2 » documents, « Names & numbers » (e-mails, liens, montants, dates, téléphones), « Dossier » sur un nom, et « Fact-check my text » par rapport à votre bibliothèque.
- **Automatiser et connecter** — `digest` relance une recherche enregistrée et ne signale que les nouveautés (répétition, ajout à un fichier, résumé, ou enregistrement d’un fichier e-mail) ; `mcp` permet à d’autres applications d’IA de chercher, lire, interroger, vérifier des faits et consulter des dossiers dans votre bibliothèque, en lecture seule.
- **Copies et dates** — « Duplicates » (documents qui sont des copies ou des quasi-copies, avec leur degré de ressemblance) et « Chronology » (chaque phrase datée, par ordre chronologique).

## Nouveautés de la 0.2.0-alpha.13

- **Écriture manuscrite : les pages de travers, à l’envers et lignées se lisent mieux** — Une page photographiée en biais est d’abord redressée, les lignes réglées d’un cahier sont retirées, et le bureau ainsi que les marges vides sont recadrés, de sorte que l’écriture remplisse l’image. Si la première bande ne ressemble pas à du langage, la page est essayée tournée d’un quart, d’un demi et de trois quarts de tour et la meilleure position est conservée : une photo prise de côté ou un scan passé à l’envers ne revient plus sous forme de charabia. Les pages hautes sont découpées entre les lignes de texte, jamais à travers l’une d’elles, et les lectures de chaque bande sont comparées séparément, si bien qu’une longue page est vérifiée ligne par ligne. Les noms de `handwriting-words.txt` sont remis à votre orthographe quand la lecture les a écrits sans diacritiques ou à une lettre près, les ș et ț roumains sortent toujours avec la virgule (jamais la cédille), le bavardage du modèle, les répétitions interminables et les caractères invisibles sont supprimés, et le prompt connaît désormais l’écriture et l’ancienne orthographe de la langue (Kurrent pour l’allemand, roumain ancien). Pour la lecture la plus soignée, définissez `COLI_HANDWRITING_QUALITY=max` : une troisième lecture à fort contraste, chacune des trois demandée d’une manière différente (lettre par lettre, chiffres et dates d’abord), et un vote.

## Nouveautés de la 0.2.0-alpha.3 à alpha.12

- **Des filtres directement dans la zone de recherche** — Tapez `ext:pdf`, `path:contracts`, `size:>1mb`, `after:2025-01`, `before:2025-06-30` ou `re:INV-\d+` (une expression régulière) à côté de vos mots et les résultats se restreignent. Ils fonctionnent dans la page web, en ligne de commande et via l’API.
- **Recherche intelligente** — Cochez « Smart search » et votre IA locale ajoute quelques synonymes et mots apparentés (sous la forme d’un simple OR, de sorte que les correspondances exactes restent en tête). Les mots supplémentaires s’affichent sous la zone. Sans moteur en marche, vous obtenez simplement la recherche normale.
- **Chat à question unique** — Cochez « Each question on its own » et le chat oublie les questions précédentes : chaque réponse vient uniquement de vos documents, avec ses sources.
- **Un serveur MCP pour d’autres applications d’IA** — `cartacolibri mcp` permet à d’autres applications d’IA de chercher dans votre bibliothèque, de lire un document et de poser des questions à son sujet via le Model Context Protocol. Il est en lecture seule, s’exécute sur votre ordinateur et n’atteint que les documents renvoyés par la recherche.
- **Un digest des nouveautés** — `cartacolibri digest NAME` relance une recherche enregistrée et ne signale que les documents apparus depuis la dernière fois. Ajoutez `--every 60` pour répéter toutes les heures, `--out report.md` pour ajouter à un fichier et `--summarize` pour obtenir un court résumé de votre IA locale.
- **Savoir jusqu’où se fier à une réponse** — Chaque réponse du chat affiche désormais un score « Grounding » : la part de chaque phrase réellement présente dans les sources qu’elle cite, avec les phrases à revérifier et les nombres qui n’apparaissent dans aucune source.
- **Comparer deux documents, et voir chaque nom et chaque nombre** — Cochez deux documents et appuyez sur « Compare 2 » pour voir, phrase par phrase, ce qui diffère entre deux versions. « Names & numbers » liste chaque e-mail, lien, montant, date et numéro de téléphone de votre bibliothèque, et où il apparaît. En ligne de commande : `compare` et `entities`.
- **Repérer les contradictions, voir la carte des sujets, suivre ce qui a changé** — « Conflicts » liste les phrases de documents différents qui concordent à un nombre ou une date près (500 contre 550). « Topic map » regroupe vos documents selon leur sujet. « What's new » liste ce qui a changé depuis une date. En ligne de commande : `conflicts`, `topics`, `changes --since`.
- **Vérifier vos propres textes par rapport à votre bibliothèque** — Collez un brouillon dans « Fact-check my text » et chaque phrase est marquée comme étayée, partiellement étayée, nombres différents ou introuvable, avec la meilleure preuve tirée de vos documents. « Dossier » rassemble tout ce que votre bibliothèque dit d’un nom ou d’un terme, avec ses dates et ses montants. Les autres applications d’IA obtiennent les deux via le serveur MCP.
- **Interroger une période, et recevoir des digests sous forme de fichier e-mail** — Dans le chat, choisissez « Documents from … to … » et la réponse ne provient que des documents modifiés durant cette période (CLI : `chat --since --until`). La carte des sujets est désormais une image de bulles sur lesquelles on peut cliquer. `digest --mail-to you@example.org` enregistre aussi chaque rapport sous forme de fichier e-mail dans le dossier outbox ; ajoutez `--sendmail` pour le remettre au programme de messagerie de votre ordinateur. Rien d’autre ne quitte votre ordinateur.
- **Connecter les services de chat que vous connaissez, et les comparer** — `cartacolibri providers` liste Ollama, LM Studio, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude et Meta ; `--provider NAME:MODEL` en utilise un pour le chat et les tâches, et `versus` pose la même question à plusieurs d’entre eux sur les mêmes passages. Les services cloud exigent `--allow-cloud` et une clé, car vos passages leur sont envoyés.
- **Historique du chat, et un bouton vers le navigateur web-grab** — Sous le chat figure désormais la liste de vos conversations passées : cherchez-y, ouvrez-en une pour la lire et reprendre là où vous vous étiez arrêté, supprimez-en une ou toutes. Elles ne sont conservées que dans votre navigateur. Dans « Bring things in », un nouveau bouton ouvre le navigateur web-grab sur la même bibliothèque. Vous pouvez aussi enregistrer tout l’historique dans un seul fichier et le réimporter ; c’est le même format ouvert que celui utilisé par Colibri Companion ([docs/CHAT-HISTORY.md](../CHAT-HISTORY.md)).
- **OCR avec LegatorOCR, « Delete selected », raisons d’omission lisibles** — Les scans et les photos peuvent désormais être lus via LegatorOCR, le même programme que celui utilisé par Colibri Companion (tesseract fonctionne toujours). Un nouveau bouton « Delete selected », `cartacolibri forget` et un ✕ à côté des fichiers ignorés les retirent définitivement de la bibliothèque, sans toucher aux fichiers. Les raisons pour lesquelles un fichier a été ignoré s’affichent maintenant dans votre langue, et la limite de taille de 80 Mo peut être relevée avec CARTACOLIBRI_MAX_FILE_MB.
- **Trouver les copies, et lire votre bibliothèque comme une chronologie** — « Duplicates » liste les documents qui sont des copies ou des quasi-copies les uns des autres, avec leur degré de ressemblance. « Chronology » place chaque phrase datée de votre bibliothèque dans l’ordre du temps, avec le document dont elle provient. En ligne de commande : `dupes`, `chronology`.
- **Rechercher par le sens, mesurer votre recherche, plus de formats** — `embed` prépare la recherche par le sens avec le modèle d’embedding de votre moteur local ; `search --mode hybrid` trouve ensuite des textes qui emploient d’autres mots que votre question, et `eval` mesure dans quelle mesure chaque mode trouve ce que vous attendez. Nouveaux formats : tar et tar.gz, feuilles et diapositives OpenDocument, fichiers Office avec macros, et les anciens doc, xls et ppt via antiword, catdoc ou LibreOffice. Les outils portant sur toute la bibliothèque (noms et nombres, copies, conflits, sujets) sont passés de plusieurs minutes à moins d’une seconde sur 20 000 documents, et les filtres voient maintenant toute la bibliothèque.
- **Des boutons qui disent la vérité, et fini la coupure à 10 minutes** — « Open the web-grab browser » vérifie désormais que le navigateur s’est réellement ouvert et, sinon, affiche la raison qu’il a donnée. Un nouveau bouton « Open LegatorOCR » à côté des options OCR ouvre la fenêtre de LegatorOCR. Une longue tâche ou un long chat (un gros modèle sur un gros groupe peut prendre de nombreuses minutes) n’est plus interrompu par la page au bout de 10 minutes avec « The operation was aborted » : seule la limite propre du moteur compte, et un minuteur indique depuis combien de temps cela tourne.
- **LegatorOCR trouve son chemin, et lit entièrement les scans larges** — CartaColibri cherche maintenant LegatorOCR à côté de lui, dans un dossier `App` et dans les dossiers d’un téléchargement décompressé, et remarque une copie que vous ajoutez sans redémarrer. Les scans JPG larges ne sont plus coupés en deux, de sorte qu’aucune ligne n’est perdue, et les PDF numérisés sont lus par OCR même lorsque poppler est installé. « Open LegatorOCR » crée aussi un dossier `from-legatorocr` qui appartient à votre bibliothèque : enregistrez-y un PDF ou un texte et il rejoint la bibliothèque à la prochaine indexation.
- **Enregistrer depuis LegatorOCR directement dans votre bibliothèque** — Quand LegatorOCR est ouvert depuis CartaColibri, son menu File propose désormais « Save PDF to the CartaColibri library ». Le PDF est placé dans le dossier `from-legatorocr` de votre bibliothèque sans boîte de dialogue de fichier (un nom existant reçoit -2, -3, … afin que rien ne soit remplacé) et est indexé avec le reste. Cela nécessite une version de LegatorOCR contenant le nouvel élément de menu ; les plus anciennes fonctionnent toujours, il suffit d’enregistrer à la main dans ce dossier.
- **Trier la bibliothèque et les résultats par n’importe quelle colonne** — Cliquez sur un en-tête de colonne dans la liste de la bibliothèque ou dans les résultats de recherche pour trier : nom de A à Z, type, taille (les plus gros d’abord) ou emplacement. Un deuxième clic inverse l’ordre, un troisième rétablit l’ordre d’origine (pour les résultats : par pertinence). La flèche dans l’en-tête indique le sens, les en-têtes fonctionnent au clavier (Tab, puis Entrée ou Espace) et les lecteurs d’écran annoncent l’ordre.
- **Ce que LegatorOCR enregistre rejoint seul la bibliothèque, et vous pouvez renommer les documents** — Les fichiers enregistrés par LegatorOCR dans le dossier `from-legatorocr` de la bibliothèque sont maintenant pris en charge automatiquement : quelques secondes après que le fichier est complet, il est indexé et apparaît dans la liste, et un message indique combien sont arrivés. Plus besoin d’appuyer sur « Update index ». Un nouveau bouton Rename à côté de Delete selected renomme le fichier lui-même dans son propre dossier (l’extension est conservée, un nom déjà pris est refusé), et l’entrée de la bibliothèque ainsi que tout groupe qui la liste suivent, si bien que rien n’est réindexé.
- **Lire des lettres manuscrites et ne garder que les événements** — Activez « Read handwriting » (dans le panneau latéral, ou `--handwriting`, ou `CARTACOLIBRI_HANDWRITING=1`) et les photos ou scans de lettres manuscrites sont envoyés à votre propre moteur d’IA, qui regarde l’image et en écrit le texte ; ce texte est indexé et consultable comme n’importe quel document. Si le modèle ne peut pas voir les images, l’OCR ordinaire est utilisé. Une nouvelle tâche, Letters: events only (`cartacolibri task letters`), rédige alors un résumé qui ne garde que ce qui s’est passé — qui, quoi, quand, où — et laisse de côté les salutations, les sentiments et les opinions ; un mot que le modèle n’a pas pu lire reste [illegible] et n’est jamais deviné. Le modèle est le premier que liste votre moteur, ou `COLI_VISION_MODEL`. Pour lire le mieux possible, l’image est d’abord redressée et ses ombres uniformisées, les pages hautes sont découpées en bandes qui se chevauchent, chaque page est lue deux fois (améliorée et brute) et les deux lectures sont comparées mot à mot ; les mots douteux sont marqués [?word], et les noms, nombres et dates ne sont jamais devinés. Le meilleur modèle de vision que liste votre moteur est choisi automatiquement, une liste de noms et de lieux dans `handwriting-words.txt` (un par ligne, dans le dossier de données de CartaColibri) aide le modèle à les orthographier, `COLI_HANDWRITING_LANG` lui indique la langue, et chaque lecture est conservée afin qu’une page ne soit jamais lue deux fois. Les images TIFF et BMP fonctionnent aussi, et `COLI_HANDWRITING_QUALITY=fast` sacrifie le soin à la vitesse. Les images ne vont qu’à un moteur situé sur cet ordinateur ou sur votre réseau local (ailleurs, il faut `COLI_ALLOW_CLOUD=1`), une page blanche n’est jamais envoyée au modèle, et une page qui échoue en cours de route reprend là où elle s’est arrêtée.

## Nouveautés de la 0.2.0-alpha.2

- **L’adresse du moteur fonctionne tout simplement** — `http://127.0.0.1:8000` et `http://127.0.0.1:8000/v1` conviennent tous deux. CartaColibri lit la liste des modèles sur `/v1/models`, choisit seul le modèle chargé et n’a plus besoin d’une page `/health`. Cela corrige le message « AI engine not running (404) ».
- **Il trouve votre IA tout seul** — CartaColibri cherche un moteur en marche sur cet ordinateur : les propres réglages de Colibri Companion, un fichier de découverte, puis les ports locaux habituels (8000, 8080, 11434, 1234, 8001, 5000). Seules les adresses de boucle locale (loopback) sont sondées. Ouvrez ⚙ pour voir ce qui a été trouvé, ou appuyez sur « Start Colibri Companion ».
- **État et vitesse en direct** — L’en-tête affiche le modèle en cours d’exécution et s’il a été trouvé automatiquement, actualisé toutes les quelques secondes. Sous chaque réponse, vous voyez les tokens utilisés et la vitesse ; en dessous de 3 tokens/s, une suggestion vous invite à choisir un modèle plus petit. Les requêtes partent vers le moteur une à la fois.
- **Pages web depuis la boîte de dialogue d’import** — Dans « Bring things in », les flux d’actualités ont cédé la place à web-grab : collez une adresse et enregistrez la page sous forme d’un fichier HTML ou MHTML autonome dans votre bibliothèque. Les flux sont toujours là, repliés.
- **Trois boutons dans le navigateur web-grab** — « Save to folder » conserve la copie texte dans votre bibliothèque, « Grab website HTML » enregistre la page (Maj+clic pour MHTML), « PDF » l’imprime en PDF. Le PDF est silencieux sous Linux ; sous Windows et macOS, la boîte de dialogue d’impression s’ouvre et vous choisissez « Save as PDF ».
- **Les pages enregistrées sont consultables** — Les fichiers `.mhtml` et `.html` sont indexés avec le bon jeu de caractères, si bien qu’une page enregistrée se retrouve comme n’importe quel document. Les éléments d’une page qui se trouvent à des adresses privées ne sont jamais récupérés ni liés.

## Démarrage rapide

Compilez-le (ou prenez le zip portable) et lancez la page locale. Pour les tâches d’IA, exécutez aussi le moteur Colibrì avec un modèle qui tient dans votre RAM (voir sa documentation) :

```bash
git clone https://github.com/chiuta/CartaColibri
cd CartaColibri
cargo build --release                       # Rust 1.90+, or use the portable zip
./target/release/cartacolibri serve         # then open http://127.0.0.1:8765/
coli web --model ~/colibri-models/<model>   # Colibrì engine, only for the AI tasks
```

Ou utilisez la ligne de commande, sans modèle nécessaire pour essayer (`--mock` est un repli hors ligne) :

```bash
cartacolibri add ~/Documents
cartacolibri search "contract*" --ext pdf,docx
cartacolibri group set Contracts ~/Documents/contracts
cartacolibri synthesize "payment terms" --group Contracts --save --mock
cartacolibri grab https://example.org/article      # web-grab (command line)
cartacolibri-browser https://example.org           # web-grab (browser)
```

## Autres commandes

| Commande | Ce qu’elle fait |
|---|---|
| `start [--folder F] [--port N] [--no-open] [--no-serve]` | Démarrage guidé : choisir un dossier, l’indexer, ouvrir la page web. |
| `doctor` | Vérifie le moteur, l’OCR, les outils PDF, le disque et le port, et affiche le correctif exact pour chaque problème. |
| `add FOLDER`, `remove FOLDER`, `folders`, `index [FOLDER]`, `problems` | Enregistre ou oublie un dossier (les fichiers ne sont jamais touchés), liste les dossiers, réindexe, et liste les fichiers qui n’ont pas pu être lus. |
| `watch [--interval S]` | Maintient l’index à jour : réanalyse les dossiers toutes les S secondes. |
| `search QUERY [--ext pdf,txt] [--min-kb N] [--max-kb N] [--path P] [--group G] [--mode bm25\|semantic\|hybrid] [--json]` | Recherche dans la bibliothèque. Mots, "expressions", préfixe*, AND/OR/NOT, et filtres directement dans la requête : `ext:pdf` `path:contracts` `size:>1mb` `after:2025-01` `before:2025-06-30` `re:INV-\d+`. |
| `list [--group G] [--json]`, `group set/list/show/rm/from-search` | Liste les documents ; les groupes sont des ensembles nommés de documents dans lesquels vous pouvez chercher ou sur lesquels vous pouvez poser des questions. |
| `summarize`, `extract`, `synthesize` (mêmes options que `task`, avec `--fields`) | Raccourcis pour les trois tâches principales : résumer chaque document, extraire des champs, ou en combiner plusieurs en une seule réponse. |
| `grab URL`, `bookmarklet` | Enregistre une page web dans la bibliothèque (HTML, MHTML ou PDF) ; le bookmarklet le fait depuis n’importe quel navigateur. |
| `serve [--port N] [--url ENGINE]` | Démarre la page web sur cet ordinateur (http://127.0.0.1:PORT). |
| `completions bash\|zsh\|fish\|powershell`, `import-json FILE` | Affiche un script de complétion par tabulation pour votre shell ; réimporte les étiquettes, étoiles, notes et groupes exportés en JSON. |
| `task NAME [request] --group G \| --tag T \| --query Q [--mock] [--verify] [--lang xx] [--save md\|html\|txt]` | les 14 tâches (compare, timeline, glossary, outline, actions, faq, flashcards, quiz, translate, explain, contradictions, summarize, extract, synthesize) ; `--verify` marque les phrases que le `[S#]` du texte n’étaye pas |
| `chat [--group G] [--since DATE] [--until DATE] [--lang xx] [--fallback]` | questions à plusieurs tours sur votre bibliothèque ; les réponses sont citées, ou disent « introuvable dans vos documents » |
| `tag add/rm/list/show`, `star [--off]`, `note` | votre propre organisation, conservée d’une réindexation à l’autre |
| `saved add/list/run/rm` | recherches enregistrées / collections intelligentes |
| `recent`, `related PATH` | ce que vous avez ouvert récemment ; documents similaires |
| `export [--saved NAME] --format md\|csv\|json\|zip` | partager un groupe, une étiquette ou une recherche enregistrée avec citations |
| `backup OUT [--index]`, `backup-check ZIP`, `restore ZIP` | sauvegarde en un seul fichier avec sommes de contrôle ; la vérifier ; la restaurer |
| `verify [--repair]` | vérifie l’index ; avec `--repair`, le reconstruit à partir de vos fichiers |
| `stats`, `timeline` | chiffres sur votre bibliothèque ; documents par mois |
| `import PATH` | marque-pages `.html`, dossier Obsidian, `.bib`, `.csv` Pocket/Raindrop, Evernote `.enex` |
| `feeds add/list/rm/poll`, `feeds opml-import/opml-export` | abonnements RSS/Atom enregistrés comme notes |
| `webwatch`, `history` | pages web surveillées avec un diff ; historique de navigation optionnel |
| `forget PATH… \| --list \| --undo PATH…` | Retire définitivement des fichiers de la bibliothèque (comme « Delete selected » dans la page web) : les fichiers eux-mêmes ne sont jamais touchés et une réindexation ne les ramène pas. `--list` les affiche, `--undo` les réadmet. |
| `providers [--json]` | Liste les services de chat que vous pouvez connecter (Ollama, LM Studio, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude, Meta) et ceux qui sont prêts. Utilisez-en un avec `--provider NAME[:MODEL]` sur `chat`, `task`, `summarize`… ; ceux du cloud exigent aussi `--allow-cloud` et une clé, car vos passages leur sont envoyés. |
| `versus "QUESTION" [--providers mock,colibri,ollama:llama3.2,mistral:MODEL…] [--group G] [--lang xx] [--allow-cloud] [--json]` | Pose la même question à plusieurs modèles sur les mêmes passages et les compare : durée, longueur, citations et nombre de citations qui semblent non étayées, puis chaque réponse. |
| `digest NAME [--every MIN] [--out FILE.md] [--summarize] [--all] [--mail-to ADDR [--sendmail]]` | Relance une recherche enregistrée et ne signale que les documents nouveaux depuis la dernière fois ; répète, ajoute à un fichier, résume avec votre IA locale, ou enregistre un fichier e-mail dans le dossier outbox. |
| `entities [--kind email\|url\|money\|date\|phone] [--group G] [--json]` | Chaque e-mail, lien, montant, date et numéro de téléphone mentionné par vos documents, avec les documents où ils apparaissent. |
| `compare A B [--json]` | Compare deux documents phrase par phrase : leur degré de ressemblance et ce qui n’est que dans l’un d’eux (A et B sont des chemins ou leurs fins). |
| `conflicts [--group G] [--json]` | Paires de phrases de documents différents qui concordent à un nombre ou une date près (500 contre 550) : des candidats à vérifier, pas des verdicts. |
| `dupes [--group G] [--min 0.6] [--json]` | Trouve les documents qui sont des copies ou des quasi-copies les uns des autres (exports, brouillons, le même fichier enregistré deux fois), avec leur degré de ressemblance et la part du plus petit contenue dans l’autre. |
| `chronology [--group G] [--limit N] [--json]` | Chaque phrase datée de la bibliothèque dans l’ordre du temps, avec le document dont elle provient (dates sous la forme 2025-03-12, 12.03.2025 ou 12/03/2025, jour d’abord ; ou avec un nom de mois dans l’une des 8 langues : 12 March 2025, 12 martie 2025). Le nombre mensuel de documents est `timeline`. |
| `embed [--embed-model M] [--batch 32] [--limit N] [--reset] [--mock] [--json]` | Prépare la recherche par le sens : le modèle d’embedding de votre moteur local transforme chaque passage en vecteur stocké dans l’index propre de la bibliothèque. Incrémental (seuls les passages nouveaux ou modifiés), reprenable (`--limit`), et rien ne quitte votre machine. Ensuite `search --mode semantic` ou `--mode hybrid` (mots et sens fusionnés) trouve des textes qui emploient d’autres mots que votre question. |
| `eval FILE [--modes bm25,semantic,hybrid] [--json]` | Mesure dans quelle mesure la recherche trouve ce que vous attendez. FILE contient une question par ligne avec les fichiers attendus (`question<TAB>file1,file2`) ou est du JSON (`[{"q": "...", "expect": ["lease.txt"]}]`). Affiche hit@1, hit@5, hit@10 et MRR pour chaque mode, ainsi que les questions qui n’ont pas été trouvées. |
| `topics [--json]` | Regroupe les documents selon leur sujet (leurs mots les plus caractéristiques). |
| `dossier TERM [--json]` | Tout ce que la bibliothèque dit d’un nom ou d’un terme : des passages par document, plus les dates et montants qui s’y trouvent. |
| `changes --since DATE [--json]` | Documents modifiés depuis une date (YYYY, YYYY-MM ou YYYY-MM-DD), les plus récents d’abord. |
| `factcheck FILE\|- [--json]` | Vérifie un texte de vous par rapport à la bibliothèque : chaque phrase est marquée étayée, partielle, nombres différents ou introuvable, avec la meilleure preuve. |
| `mcp [--url ENGINE] [--mock]` | Serveur MCP via stdio pour que d’autres applications d’IA puissent chercher, lire, interroger, vérifier des faits et consulter des dossiers dans votre bibliothèque (lecture seule). |

## Comment tout s’articule

Couche 0 — vos dossiers (lecture seule) → RAG-fetch — index, recherche, groupes → RAG-CARTA — tâches d’IA via le moteur Colibrì.

## Foire aux questions

**Que signifie « local » ?**  
Tout s’exécute sur votre propre ordinateur : la page, l’index de recherche et le modèle d’IA. Cela fonctionne même câble réseau débranché. La seule exception est web-grab, qui récupère les pages web que vous demandez.

**Mes données sont-elles envoyées quelque part ?**  
Non. Il n’y a ni cloud, ni compte, ni télémétrie, ni analyse d’audience. Le seul trafic qui quitte votre machine, ce sont les pages web que vous demandez explicitement à web-grab de récupérer. Les détails figurent dans « Confidentialité et sécurité ».

**Colibrì ne tourne pas. Puis-je quand même l’utiliser ?**  
Oui. La Library et la recherche n’ont jamais besoin d’un modèle. Pour summarize, extract et synthesize, cochez **Offline mode (no model)** (`--mock` en ligne de commande) : vous obtenez une réponse simple construite à partir de vos fichiers, avec citations, mais sans véritable formulation d’IA. Pour de vraies réponses, démarrez le moteur Colibrì.

**Qu’est-ce que Colibrì, et en ai-je besoin ?**  
[Colibrì](https://github.com/JustVugg/colibri) est un moteur local distinct qui exécute le modèle de langage. Vous n’en avez besoin que pour les réponses d’IA. Choisissez un modèle dont le fichier est plus petit que votre RAM libre, et commencez par un petit. Voir la documentation propre de Colibrì.

**Quels fichiers peut-il lire ?**  
Texte et notes (txt, md, rst, log, csv, json, yaml, html, rtf), fichiers PDF, Word, OpenDocument, PowerPoint et Excel (docx, odt, pptx, xlsx), epub et, avec l’OCR activé, images et PDF numérisés. Également les e-mails (eml, mbox), calendriers et contacts (ics, vcf), archives zip, tar et tar.gz, feuilles et diapositives OpenDocument (ods, odp), et les anciens fichiers doc, xls et ppt lorsque antiword, catdoc ou LibreOffice est installé.

**Et les scans et les photos de documents ?**  
Activez l’OCR (`--ocr`, ou `CARTACOLIBRI_OCR=1`). Il faut que `tesseract` soit installé sur votre ordinateur, plus `pdftoppm` pour les PDF numérisés. La page vous indique quand tesseract est absent.

**Comment mettre à jour ?**  
Version portable : téléchargez le zip plus récent et décompressez-le. Depuis les sources : `git pull`, puis `cargo build --release`. Vos données dans `~/.cartacolibri` restent où elles sont, et l’index se rafraîchit tout seul, uniquement pour ce qui a changé.

**Comment tout supprimer ?**  
Supprimez le dossier du programme, puis supprimez le dossier d’état `~/.cartacolibri` (ou l’endroit où pointe `CARTACOLIBRI_HOME`). C’est tout : vos propres documents n’ont jamais été touchés.

**Quelque chose de particulier sous Windows ou macOS ?**  
Le zip portable existe pour les deux, mais Linux est le système le mieux testé. Le navigateur web-grab est compilé en CI pour Windows et macOS et n’y a jamais été exécuté à la main. Windows a besoin du runtime WebView2 pour lui. Si votre système vous demande de confirmer l’ouverture d’un programme téléchargé, ne confirmez que si vous l’avez obtenu sur la page du projet.

**Pourquoi « alpha » ?**  
Parce qu’il est jeune : le cœur fonctionne et est testé, mais pas sur tous les systèmes, et les vérifications automatiques sur GitHub ne sont pas encore confirmées. Attendez-vous à des aspérités, et signalez-les-nous.

**Peut-il chercher par le sens, et pas seulement par les mots ?**  
Oui, en option. Exécutez `cartacolibri embed` une fois : le modèle d’embedding de votre moteur local transforme chaque passage en nombres, stockés dans votre propre fichier d’index (par la suite, seuls les passages nouveaux ou modifiés sont refaits). Ensuite `search --mode hybrid` (ou `semantic`) trouve un texte même lorsqu’il emploie d’autres mots que votre question. Il faut un modèle d’embedding dans le moteur (pour Ollama : `ollama pull nomic-embed-text`). Sans lui, la recherche par mots fonctionne exactement comme avant. `cartacolibri eval` mesure dans quelle mesure chaque mode trouve ce que vous attendez.

**Que ne peut-il pas faire ?**  
Il n’a pas d’agents qui agissent de leur propre chef, pas de recherche sur le web, pas de comptes utilisateur, pas d’application pour téléphone et pas de synchronisation entre ordinateurs. La recherche par mots est exacte, mais les outils d’analyse (conflits, doublons, chronologie, noms et nombres) emploient des règles sur les mots et les nombres, pas de la compréhension : ils signalent des points à vérifier, ce ne sont pas des verdicts. Les réponses valent ce que vaut le modèle que vous exécutez en local. Les 8 traductions n’ont pas été vérifiées par des locuteurs natifs, et le projet est en alpha. Les e-mails en .msg et .pst ne sont pas lus (exportez-les en .eml ou .mbox), et l’audio et la vidéo ne sont pas transcrits.

**Comment les étiquettes, étoiles et notes survivent-elles à la réindexation ?**  
Elles ne sont pas stockées dans l’index de recherche. Elles vivent dans un petit fichier à elles, `organize.json`, dans votre dossier `<home>`, liées au chemin de chaque document. Ainsi **Update index**, une réindexation complète et même **Check/Repair** (qui reconstruit l’index) les laissent intactes. Si vous renommez ou déplacez un fichier, il compte comme un nouveau document, donc les étiquettes restent attachées à l’ancien chemin.

**Comment sauvegarder et restaurer ?**  
Ouvrez **Stats** et appuyez sur **Download a backup** (cochez la case pour inclure l’index), ou exécutez `cartacolibri backup my.zip`. C’est un unique zip avec sommes de contrôle, contenant vos étiquettes, notes, groupes, recherches enregistrées et notes importées, jamais vos documents originaux. `cartacolibri backup-check my.zip` le teste, et `cartacolibri restore my.zip` remet tout en place. Conservez le zip ailleurs que sur cet ordinateur.

**Comment importer des marque-pages, Obsidian ou Zotero ?**  
Cliquez sur **Bring things in** dans la Library, ou exécutez `cartacolibri import PATH`. Il comprend un export de marque-pages du navigateur (`.html`), un dossier de coffre Obsidian, un fichier Zotero/BibTeX `.bib`, des fichiers `.csv` Pocket ou Raindrop et des exports Evernote `.enex`. Chaque élément devient une petite note dans votre bibliothèque que vous pouvez chercher, étiqueter et citer. Vos originaux sont seulement lus.

**Comment fonctionnent les flux ?**  
Dans **Bring things in → News feeds**, collez une adresse RSS ou Atom et appuyez sur **Subscribe**. Quand vous appuyez sur **Check now** (ou exécutez `cartacolibri feeds poll`), les nouveaux éléments sont enregistrés comme notes et indexés, de sorte que vous pouvez les chercher et poser des questions à leur sujet. Rien ne s’exécute tout seul en arrière-plan. Vous pouvez importer et exporter vos abonnements en OPML.

**Que fait « verify citations » ?**  
Une fois que l’IA a répondu, CartaColibri relit chaque phrase. Si une phrase n’a pas de citation `[S#]`, ou si la source citée ne contient pas réellement ce que dit la phrase, elle est marquée `[unsupported]`. C’est un filet de sécurité rapide, pas une garantie : ouvrez quand même la source pour tout ce qui est important.

**Pourquoi une page web a-t-elle été refusée ?**  
web-grab ne récupère que des pages publiques. Les adresses de votre propre machine ou d’un réseau privé (`localhost`, `192.168.x.x`, `10.x.x.x` et similaires) sont refusées, afin qu’une page web ne puisse jamais le tromper pour lui faire lire vos services internes. Si vous le voulez vraiment, par exemple pour votre propre intranet, lancez CartaColibri avec `CARTACOLIBRI_GRAB_LOCAL=1`.

## Quand quelque chose ne va pas

Essayez d’abord `cartacolibri doctor` : il vérifie votre installation et vous dit quoi corriger.

| Symptôme | Cause probable | Que faire |
|---|---|---|
| `cartacolibri: command not found` | Le dossier du programme n’est pas dans votre PATH. | Exécutez-le avec son chemin complet, par exemple `./target/release/cartacolibri`, ou utilisez le lanceur du zip portable. |
| La page ne s’ouvre pas à `http://127.0.0.1:8765/` | La page locale ne tourne pas, ou le port est pris. | Exécutez `cartacolibri start`. Si le port est occupé, exécutez `cartacolibri serve --port 8766` et ouvrez cette adresse. |
| Vous ne savez pas ce qui ne va pas | Il manque quelque chose dans l’installation. | Exécutez `cartacolibri doctor` : il vérifie l’installation et vous dit quoi corriger. |
| Les tâches d’IA disent qu’elles ne peuvent pas joindre Colibrì | Le moteur Colibrì ne tourne pas, ou écoute sur une autre adresse (par défaut `http://127.0.0.1:8000`). | Démarrez-le (`coli web --model ~/colibri-models/<model>`), ou indiquez son adresse avec `--url`. En attendant, cochez **Offline mode (no model)**. |
| Les nouveaux fichiers n’apparaissent pas dans la recherche | L’index ne les a pas encore vus. | Cliquez sur **Update index**, ou exécutez `cartacolibri index`. `cartacolibri watch` le maintient à jour automatiquement. |
| Certains fichiers sont listés sous « Files skipped » | Ils sont corrompus, protégés, non pris en charge ou ce sont des scans. | Exécutez `cartacolibri problems` pour voir pourquoi. Pour les scans, activez l’OCR. |
| Les scans et images ne donnent aucun texte | L’OCR est désactivé, ou `tesseract` n’est pas installé. | Installez `tesseract` (et `pdftoppm` pour les PDF) et ajoutez `--ocr`, ou définissez `CARTACOLIBRI_OCR=1`. |
| La réponse dit NOT FOUND | Les fichiers choisis ne contiennent pas l’information. C’est voulu : il ne devine jamais. | Vérifiez que le bon groupe est sélectionné, reformulez la question, ou ajoutez au groupe les fichiers manquants. |
| Le navigateur web-grab ne s’ouvre pas | Un composant système manque. | Linux : installez `libwebkit2gtk-4.1`. Windows : installez le runtime WebView2. En attendant, `cartacolibri grab URL` fonctionne sans lui. |
| Votre propre script reçoit `403 missing X-Colibri-UI header` | C’est un contrôle de sécurité, pas un bogue. | Envoyez l’en-tête `X-Colibri-UI: 1` avec chaque appel à `/carta/*`. |
| L’index semble cassé : résultats étranges, fichiers manquants, une erreur concernant la base de données | Le fichier d’index a été endommagé (par exemple par un plantage ou un disque plein), ou n’est plus synchronisé avec vos dossiers. | Ouvrez **Stats**, appuyez sur **Check the index** puis sur **Repair the index**, ou exécutez `cartacolibri verify --repair`. Il reconstruit l’index à partir de vos fichiers ; vos étiquettes, notes et groupes sont conservés. |
| Un fichier a été ignoré parce qu’il était « too slow » | Sa lecture a dépassé la limite de temps (120 secondes par défaut), généralement un PDF énorme ou endommagé ou un très gros scan. | Relevez la limite, par exemple `CARTACOLIBRI_EXTRACT_TIMEOUT=600`, puis **Update index**. Ou découpez / réexportez le fichier. La raison est affichée sous « Files skipped ». |
| « AI engine not running … (404) » | L’adresse pointe vers autre chose que le moteur, ou aucun modèle n’est chargé. | Ouvrez ⚙, appuyez sur « Find the engine » et choisissez l’adresse listée ; `…:8000` comme `…:8000/v1` fonctionnent. Assurez-vous qu’un modèle est chargé dans Colibri Companion. |

## Glossaire en mots simples

- **Index** — Un catalogue des mots contenus dans vos fichiers, conservé pour que les recherches prennent un clin d’œil au lieu de tout relire.
- **RAG** — « Retrieval-augmented generation » (génération augmentée par la recherche) : on trouve d’abord les passages pertinents dans vos fichiers, puis on laisse l’IA répondre en s’appuyant uniquement sur eux.
- **Citation [S1]** — Un repère comme [S1] ou [S2] dans une réponse. Il renvoie au fichier source d’où vient la phrase, afin que vous puissiez la vérifier.
- **Groupe** — Une liste nommée de fichiers (un projet, un thème) dans laquelle vous pouvez chercher ou sur laquelle vous pouvez poser des questions encore et encore.
- **Gateway** — La petite adresse web (par défaut `http://127.0.0.1:8000`) par laquelle CartaColibri parle au moteur Colibrì.
- **Snapshot** — Une copie HTML enregistrée d’une page web, faite chaque fois que vous l’enregistrez avec web-grab, pour garder ce qu’elle disait ce jour-là.
- **Watch** — Deux choses : `cartacolibri watch` maintient votre index à jour, et `cartacolibri webwatch` récupère de nouveau les pages que vous suivez et montre ce qui a changé.

## Confidentialité et sécurité

- **Où sont conservées les choses.** Tout ce que CartaColibri écrit se trouve dans un seul dossier, `<home>` : par défaut `~/.cartacolibri`, ou le dossier indiqué dans `CARTACOLIBRI_HOME`. À l’intérieur : `index.sqlite` (l’index de recherche), `groups.json`, `library/uploads/` (les fichiers que vous téléversez), `outputs/` (les résultats que vous avez choisi d’enregistrer), `snapshots/` et `web.json` (pages web enregistrées), `highlights.json`, `watch.json`, `settings.json` et `clip.token` (un secret pour le bookmarklet : ne le partagez pas).
- **Vos originaux sont en lecture seule.** CartaColibri lit vos documents et ne les modifie, ne les déplace ni ne les supprime jamais.
- **La page est strictement locale.** Le serveur n’écoute que sur `127.0.0.1`, si bien que les autres ordinateurs de votre réseau ne peuvent pas l’atteindre. Il refuse aussi les requêtes dont l’adresse ou l’origine n’est pas locale.
- **L’en-tête `X-Colibri-UI`.** Chaque appel que la page fait à son propre serveur porte cet en-tête. Une page web que vous visitez dans un autre onglet ne peut pas l’ajouter, et ne peut donc pas obliger votre navigateur à solliciter l’application locale dans votre dos.
- **Rien ne quitte `127.0.0.1` sauf les pages que vous demandez de récupérer.** Pas de télémétrie, pas d’analyse d’audience, pas de cloud. web-grab ne récupère que les adresses que vous lui donnez (et les pages que vous avez choisi de surveiller). Le site de présentation ne charge lui non plus rien depuis d’autres serveurs.
- **L’historique est désactivé par défaut.** L’historique du navigateur web-grab n’existe que si vous l’activez (`cartacolibri history on`), reste sur votre disque, et `cartacolibri history clear` l’efface.

## État des lieux en toute franchise

CartaColibri est un logiciel **alpha** (version 0.2.0-alpha) : il fonctionne, mais attendez-vous à des aspérités et gardez des sauvegardes de tout ce qui est important. Linux est la plateforme la mieux testée : le navigateur web-grab y est autotesté en CI. Sous **Windows et macOS**, le navigateur est compilé en CI mais n’a **jamais été exécuté à la main**. Les vérifications automatiques sur GitHub (CI) passent sous Linux, Windows et macOS. Vos documents sont en sécurité dans tous les cas, car ils ne sont jamais que lus. Les téléchargements portables pour Linux, Windows et macOS se trouvent sur la page **Releases** de GitHub (marqués comme préversion).

## Sécurité

Vous avez trouvé une vulnérabilité ? Merci de la signaler en privé, comme décrit dans [SECURITY.md](SECURITY.md) ; merci de ne pas ouvrir d’abord un ticket public. La manière dont le serveur se défend (boucle locale uniquement, en-tête `X-Colibri-UI`, aucune adresse privée dans web-grab, originaux en lecture seule) est consignée dans [docs/threat-model.md](docs/threat-model.md).

## Licence et crédits

CartaColibri est publié sous **licence MIT**. C’est une implémentation Rust clean-room : il communique avec le moteur [Colibrì](https://github.com/JustVugg/colibri) (JustVugg, Apache-2.0) uniquement par sa passerelle HTTP publique et ne contient aucun de ses codes. La couche d’index et de recherche suit le comportement décrit dans le manuel public de DocFetcher ; aucun code de DocFetcher n’est utilisé. Le navigateur web-grab est construit sur la webview propre au système d’exploitation et ne contient aucun code de Falkon.

**Alexandru-Ionuț Chiuță** · **Alexandru Dumbrava** (coauteur)

## Plus

[Documentation complète](docs/cartacolibri.md) · [Moteur Colibrì](https://github.com/JustVugg/colibri) · [Contribuer](CONTRIBUTING.md) · [📄 Tutoriel PDF illustré](docs/cartacolibri/CartaColibri-Tutorial.en.pdf)

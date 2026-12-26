<p align="center"><img src="../../assets/cartacolibri-logo.png" width="320" alt="CartaColibri — Local AI Library"></p>

<p align="center"><b>Tes documents, interrogeables et expliqués — 100 % en local.</b></p>

<p align="center"><a href="README.en.md">English</a> · <a href="README.ro.md">Română</a> · <b>Français</b> · <a href="README.it.md">Italiano</a> · <a href="README.es.md">Español</a> · <a href="README.pt.md">Português</a> · <a href="README.de.md">Deutsch</a> · <a href="README.hu.md">Magyar</a> · <a href="README.uk.md">Українська</a> · <a href="README.tr.md">Türkçe</a> · <a href="README.crh.md">Qırımtatarca</a> · <a href="README.ru.md">Русский</a> · <a href="README.sr.md">Српски</a> · <a href="README.sk.md">Slovenčina</a> · <a href="README.bg.md">Български</a> · <a href="README.hr.md">Hrvatski</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.yi.md">ייִדיש</a> · <a href="README.cs.md">Čeština</a> · <a href="README.pl.md">Polski</a> · <a href="README.hy.md">Հայերեն</a> · <a href="README.rue.md">Русиньскый</a> · <a href="README.sq.md">Shqip</a> · <a href="README.mk.md">Македонски</a> · <a href="README.rmy.md">Romani (Vlax)</a> · <a href="README.eo.md">Esperanto</a> · <a href="README.la.md">Latina</a></p>

CartaColibri est une bibliothèque IA locale construite sur le moteur Colibrì. Elle indexe les dossiers que tu choisis, te laisse les interroger en un éclair, puis demande à un modèle de langage local de résumer, d’extraire des données ou de synthétiser des groupes de fichiers — en citant toujours le fichier source. Rien ne quitte ton ordinateur et tes originaux ne sont jamais modifiés.

## Tes 5 premières minutes

Aucune expérience requise. Trois étapes et tu auras interrogé et résumé tes propres fichiers.

1. **Lance-la.** Décompresse le zip portable et lance le lanceur, ou tape `cartacolibri start` dans un terminal. Ton navigateur affiche la page locale, `http://127.0.0.1:8765/`.
2. **Ajoute un dossier.** Sur la page, ouvre **Bibliothèque**, saisis le chemin d’un dossier comme `~/Documents` et clique sur **Ajouter un dossier**. La première indexation d’un gros dossier peut prendre quelques minutes. Tes fichiers sont seulement lus, jamais modifiés.
3. **Cherche, puis demande.** Ouvre **RAG-fetch**, cherche un mot, coche quelques fichiers et crée un groupe. Ouvre ensuite **RAG-CARTA**, choisis **Résumer** et clique sur **Lancer**. Pas encore de modèle IA ? Coche **Mode hors ligne (sans modèle)** et essaie quand même.

Tu préfères le terminal ? Les mêmes trois étapes :

```bash
cartacolibri start                 # step 1 - leave this window open (use a second one for the rest)
cartacolibri add ~/Documents       # step 2
cartacolibri group set Demo ~/Documents
cartacolibri summarize "main points" --group Demo --mock   # step 3 - --mock = no AI model needed
```

## Ce qu’elle fait

- **Bibliothèque** — tous les documents locaux avec leur emplacement ; ajoute ou retire des dossiers, envoie des fichiers, consulte-les, enregistre du texte OCR si tu veux.
- **RAG-fetch** — index plein texte incrémental façon DocFetcher (mots, « expressions », préfixe*, AND/OR/NOT, filtres par type, taille, emplacement) et **groupes** de fichiers réutilisables.
- **RAG-CARTA** — trois tâches locales sur un groupe : **résumer**, **extraire** (tableau ou JSON, « NOT FOUND » plutôt que des suppositions), **synthétiser** (thèmes, points communs, contradictions). Chaque réponse cite [S1], [S2]… et liste ses sources.
- **Privé par conception** — ni cloud ni télémétrie ; les originaux sont seulement lus. 27 langues: EN, RO, FR, IT, ES, PT, DE, HU, UK, TR, CRH, RU, SR, SK, BG, HR, EL, YI, CS, PL, HY, RUE, SQ, MK, RMY, EO, LA.
- **web-grab** — un petit navigateur en Rust (clean-room) avec onglets, qui connaît ta bibliothèque : un badge quand la page est déjà enregistrée (et quand elle a changé), des documents liés pendant que tu navigues, enregistrement en un clic, questions à ton Colibrì local sur une page — ou sur tous les onglets ouverts, avec citations. Une commande et un bookmarklet couvrent les autres navigateurs. Aussi : 🖍 surlignages enregistrés avec la page, 👁 pages surveillées avec le détail des changements (`cartacolibri webwatch`), instantané HTML à chaque sauvegarde, historique consultable optionnel (`cartacolibri history on`), 🗂📝📊 résumé ou extraction sur tous les onglets, et `?question` dans la barre d'adresse pour interroger toute ta bibliothèque.

## Fonctions avancées

- **Trouve** — une barre de progression pendant l’indexation ; « Tu voulais dire… ? » pour les fautes de frappe, avec des suggestions quand rien ne correspond ; les doublons listés et une raison claire pour chaque fichier ignoré. Écris des filtres directement dans la zone (`ext:pdf`, `path:`, `size:>1mb`, dates `after:`/`before:`, expressions régulières `re:`), coche **Recherche intelligente** pour ajouter des mots proches et vois le nombre de réponses par type de fichier.
- **Organise** — des étiquettes, une étoile et une note privée sur chaque document ; elles survivent à la réindexation. Vois les documents liés, ce que tu as ouvert récemment et le plus souvent, et enregistre des recherches comme collections intelligentes.
- **14 tâches** — comparer, chronologie, glossaire, plan, actions, FAQ, fiches, quiz, traduire, expliquer, contradictions, plus résumer, extraire et synthétiser. Coche **vérifier les citations** pour repérer les phrases que les sources n’appuient pas, et choisis la langue de la réponse.
- **Chat** — pose des questions à la suite sur toute ta bibliothèque ou sur un groupe. Les réponses citent leurs sources, ou disent honnêtement « introuvable dans tes documents » au lieu de deviner. Chaque réponse affiche un score d’**Ancrage dans les sources** et signale les phrases ou nombres que les sources n’appuient pas. Coche « Chaque question à part » pour ne rien retenir, ou limite les documents à une période.
- **Partage et protège** — exporte un groupe, une étiquette ou une recherche en Markdown, CSV, JSON ou zip, avec citations ; une vue Statistiques avec graphiques et chronologie ; une sauvegarde en un seul fichier avec sommes de contrôle ; Vérifier/Réparer pour l’index.
- **Fais entrer des choses** — importe les favoris du navigateur, un dossier Obsidian, Zotero/BibTeX, un CSV Pocket/Raindrop ou des exports Evernote, et suis des flux RSS/Atom (OPML en import et export) : ils deviennent des notes interrogeables. Les e-mails, agendas, sous-titres et notebooks sont aussi indexés.
- **Analyses** — “Contradictions” (même phrase, autre nombre ou date), “Carte des sujets” (bulles), “Nouveautés” depuis une date, “Comparer 2” documents, “Noms et nombres” (e-mails, liens, montants, dates, téléphones), “Dossier” sur un nom et “Vérifier mon texte” face à la bibliothèque.
- **Automatise et connecte** — `digest` relance une recherche enregistrée et ne signale que les nouveautés (répète, ajoute à un fichier, résume ou enregistre un fichier e-mail) ; `mcp` permet à d’autres applications d’IA de chercher, lire, interroger, vérifier et demander des dossiers dans ta bibliothèque, en lecture seule.
- **Copies et dates** — “Doublons” (documents copies ou quasi-copies, avec leur ressemblance) et “Chronologie” (toutes les phrases datées dans l’ordre du temps).
- **Plus d’analyses** — l’examen de la bibliothèque, ce qui manque, l’échelle des réponses, l’équipe de nuit, les reçus, les questions permanentes, l’avocat du diable, la recherche dans toutes les langues, les corrections d’écriture manuscrite et le prêt entre bibliothèques ; plus le fil de chaque document et « Montrer sur la page » pour les passages cités à partir de scans.

## Nouveautés de la 0.2.0-alpha.15

- **L’examen de la bibliothèque** — CartaColibri se note maintenant lui-même sur tes documents. `cartacolibri exam` (ou « Plus d’analyses » → « Examen de la bibliothèque ») fabrique des questions à partir de phrases de tes propres fichiers, si bien qu’on sait quel document doit revenir, et te dit à quelle fréquence chaque mode de recherche le trouve, avec une note de 1 à 10 et des conseils. Il mesure la recherche ; il ne juge pas si la formulation d’un modèle est vraie.
- **Ce qui manque** — `gaps` liste, sans aucune IA, ce que ta bibliothèque n’a pas : les documents mentionnés mais absents (« Annexe 3 », « nr. 412/2025 »), les trous dans les noms de fichiers numérotés (inv-101, inv-102, inv-104 → il manque 103) et les mois sans aucun document dans un flux par ailleurs régulier.
- **L’échelle des réponses** — Une question ne monte désormais que jusqu’où il le faut. `ladder` répond d’abord hors ligne, tout de suite, sans modèle ; le modèle n’est interrogé que si cette réponse ne couvre pas la question. Tu vois quel échelon a répondu et combien de temps chacun a mis.
- **L’équipe de nuit** — `night run` fait une fiche pour chaque nouveau document pendant que tu n’as pas besoin de l’ordinateur : un résumé, les questions auxquelles il répond, les dates, les montants et les contacts. Le jour, `night ask` (ou « Équipe de nuit » dans la page) répond tout de suite à partir des fiches, et le modèle, lent, ne sert que pour ce que les fiches ne couvrent pas.
- **Des reçus pour les réponses** — Chaque réponse peut être enregistrée sous forme de reçu : la question, les passages cités et une somme de contrôle SHA-256 de chaque fichier source. `receipt check` dit à quiconque possède les mêmes fichiers — sans IA et sans bibliothèque — si les fichiers sont inchangés et si chaque passage figure réellement dans son fichier. Un reçu montre qu’une réponse correspond à certains fichiers ; ce n’est pas une signature et il ne prouve pas qui l’a fait.
- **Les questions permanentes** — Enregistre une question, pas une recherche. `standing run` y répond de nouveau après l’arrivée de nouveaux documents et ne signale que ce qui a changé dans la réponse : les phrases nouvelles, celles qui ont disparu, et les documents nouveaux parmi ses sources.
- **L’avocat du diable** — Écris une affirmation et `devil` liste ce qui, dans ta bibliothèque, la soutient et ce qui la contredit — une phrase sur la même chose avec un nombre différent ou une négation — ainsi que le nombre de documents indépendants de chaque côté. Aucun modèle n’est utilisé. C’est une liste d’endroits à lire, pas un verdict.
- **Demande dans une langue, trouve dans toutes** — `xsearch` traduit ta question, avec ton propre moteur, dans les langues dans lesquelles tes documents sont écrits et recherche chaque version ; chaque résultat indique quelle langue l’a trouvé, et les passages restent dans leur langue d’origine. Tu peux saisir les traductions toi-même (`--tr`), donc cela marche aussi sans moteur.
- **Des citations au millimètre** — Pour un passage cité à partir d’un scan ou d’une photo, « Montrer sur la page » dessine des rectangles sur l’image exactement là où se trouve le passage ; pour un PDF avec une couche de texte, il donne la page. En ligne de commande : `locate`. Les images nécessitent tesseract, les fichiers PDF nécessitent poppler.
- **Ton écriture, apprise grâce aux corrections** — Quand un mot manuscrit a été mal lu, enregistre-le avec `hand correct WRONG RIGHT` (ou « Corrections d’écriture manuscrite »). La bonne graphie est donnée au modèle pour les pages suivantes du même scripteur, et la même erreur de lecture est rectifiée par la suite. Chaque scripteur peut avoir son propre profil. Rien n’est entraîné et rien ne quitte l’ordinateur.
- **Le fil d’un document** — `trail PATH` (ou « Fil du document » dans la visionneuse) montre comment un document est entré et ce qui lui est arrivé depuis : téléversé, enregistré depuis le web, arrivé de LegatorOCR, indexé, renommé, cité dans une réponse. Les étapes seulement déduites de l’emplacement ou du nom du fichier sont marquées comme des suppositions.
- **Le prêt entre bibliothèques** — Avec `lend serve`, un autre CartaColibri de ton réseau peut poser une question à ta bibliothèque au moyen de `borrow`. Ta bibliothèque cherche les passages et ils t’attendent ; seuls ceux que tu approuves sont remis — un nom de fichier et le texte, jamais un fichier ni un chemin de dossier. C’est désactivé tant que tu ne le lances pas, cela exige ton jeton et utilise du HTTP simple : utilise-le sur un réseau de confiance.

## Nouveautés des 0.2.0-alpha.3 à alpha.14

- **Des filtres directement dans la zone de recherche** — Écris `ext:pdf`, `path:contrats`, `size:>1mb`, `after:2025-01`, `before:2025-06-30` ou `re:FAC-\d+` (expression régulière) à côté de tes mots et les résultats se resserrent. Ils marchent dans la page web, en ligne de commande et via l’API.
- **Recherche intelligente** — Coche « Recherche intelligente » et ton IA locale ajoute quelques synonymes et mots proches (en simple OR : les correspondances exactes restent en tête). Les mots ajoutés s’affichent sous la zone. Sans moteur en marche, tu obtiens simplement la recherche normale.
- **Chat question par question** — Coche « Chaque question à part » et le chat oublie les questions précédentes : chaque réponse vient uniquement de tes documents, avec ses sources.
- **Un serveur MCP pour d’autres applications d’IA** — `cartacolibri mcp` permet à d’autres applications d’IA de chercher dans ta bibliothèque, de lire un document et de l’interroger via le Model Context Protocol. Il est en lecture seule, tourne sur ton ordinateur et n’atteint que les documents renvoyés par la recherche.
- **Un récapitulatif des nouveautés** — `cartacolibri digest NOM` relance une recherche enregistrée et ne signale que les documents apparus depuis la dernière fois. Ajoute `--every 60` pour répéter toutes les heures, `--out rapport.md` pour ajouter à un fichier et `--summarize` pour un court résumé par ton IA locale.
- **Savoir jusqu’où se fier à une réponse** — Chaque réponse du chat affiche désormais un score « Ancrage dans les sources » : la part de chaque phrase réellement retrouvée dans les sources citées, avec les phrases à revérifier et les nombres absents de toute source.
- **Compare deux documents et vois tous les noms et nombres** — Coche deux documents et appuie sur « Comparer 2 » pour voir, phrase par phrase, ce qui diffère entre deux versions. « Noms et nombres » liste tous les e-mails, liens, montants, dates et téléphones de ta bibliothèque, et où ils apparaissent. En ligne de commande : `compare` et `entities`.
- **Repère les contradictions, vois la carte des sujets, suis ce qui a changé** — « Contradictions » liste les phrases de documents différents identiques à un nombre ou une date près (500 contre 550). « Carte des sujets » regroupe tes documents par thème. « Nouveautés » liste ce qui a changé depuis une date. En ligne de commande : `conflicts`, `topics`, `changes --since`.
- **Vérifie ton propre texte face à ta bibliothèque** — Colle un brouillon dans « Vérifier mon texte » : chaque phrase est marquée confirmée, en partie, nombres différents ou introuvable, avec la meilleure preuve de tes documents. « Dossier » rassemble tout ce que ta bibliothèque dit d’un nom ou d’un terme, avec ses dates et montants. Les autres applications d’IA y accèdent via le serveur MCP.
- **Interroge sur une période et reçois les récapitulatifs en fichier e-mail** — Dans le chat, choisis « Documents depuis … jusqu’à … » et la réponse vient seulement des documents modifiés sur cette période (en ligne de commande : `chat --since --until`). La carte des sujets est désormais une image de bulles cliquables. `digest --mail-to toi@example.org` enregistre aussi chaque rapport comme fichier e-mail dans le dossier outbox ; ajoute `--sendmail` pour le confier au programme de messagerie de ton ordinateur. Rien d’autre ne quitte ton ordinateur.
- **Connecte les services de chat que tu connais et compare-les** — `cartacolibri providers` liste Ollama, LM Studio, openset-llm, Locally Uncensored, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude et Meta ; `--provider NOM:MODÈLE` en utilise un pour le chat et les tâches, et `versus` pose la même question à plusieurs sur les mêmes passages. Les services cloud demandent `--allow-cloud` et une clé, car tes passages leur sont envoyés.
- **Historique du chat et bouton vers le navigateur web-grab** — Sous le chat se trouve maintenant la liste de tes conversations : cherche-les, ouvre-en une pour la relire et continuer là où tu t’étais arrêté, supprime-en une ou toutes. Elles ne sont gardées que dans ton navigateur. Dans « Importer des éléments », un nouveau bouton ouvre le navigateur web-grab sur la même bibliothèque. Tu peux aussi enregistrer tout l’historique dans un fichier et le réimporter ; c’est le même format ouvert que Colibri Companion ([docs/CHAT-HISTORY.fr.md](../CHAT-HISTORY.fr.md)).
- **OCR avec LegatorOCR, « Supprimer la sélection », raisons d’omission lisibles** — Les scans et les photos peuvent maintenant être lus via LegatorOCR, le même programme que Colibri Companion (tesseract fonctionne toujours). Un nouveau bouton « Supprimer la sélection », `cartacolibri forget` et un ✕ à côté des fichiers ignorés les retirent pour de bon de la bibliothèque, sans toucher aux fichiers. Les raisons d’omission s’affichent dans ta langue, et la limite de 80 Mo se relève avec CARTACOLIBRI_MAX_FILE_MB.
- **Trouve les copies, lis ta bibliothèque comme une chronologie** — « Doublons » liste les documents qui sont des copies ou quasi-copies, avec leur ressemblance. « Chronologie » range toutes les phrases datées de ta bibliothèque dans l’ordre du temps, avec leur document. En ligne de commande : `dupes`, `chronology`.
- **Recherche par le sens, mesure de la recherche, plus de formats** — `embed` prépare la recherche par le sens avec le modèle d’embeddings de ton moteur local ; `search --mode hybrid` trouve alors des textes qui emploient d’autres mots que ta question, et `eval` mesure à quel point chaque mode trouve ce que tu attends. Nouveaux formats : tar et tar.gz, feuilles et présentations OpenDocument, fichiers Office avec macros, et anciens doc, xls et ppt via antiword, catdoc ou LibreOffice. Les outils sur toute la bibliothèque (noms et nombres, copies, conflits, sujets) sont passés de minutes à moins d’une seconde pour 20 000 documents, et les filtres voient maintenant toute la bibliothèque.
- **Des boutons honnêtes, et plus de coupure à 10 minutes** — « Ouvrir le navigateur web-grab » vérifie maintenant que le navigateur s’est vraiment ouvert et, sinon, montre la raison donnée. Un nouveau bouton « Ouvrir LegatorOCR », près des options d’OCR, ouvre la fenêtre de LegatorOCR. Une tâche ou un chat long (un gros modèle sur un gros groupe peut prendre des minutes) n’est plus coupé par la page après 10 minutes avec « The operation was aborted » : seule la limite du moteur compte, et un chronomètre montre depuis quand ça tourne.
- **LegatorOCR est mieux trouvé, et les scans larges sont lus en entier** — CartaColibri cherche maintenant LegatorOCR à côté de lui, dans un dossier `App` et dans les dossiers d’une archive décompressée, et remarque une copie ajoutée sans redémarrage. Les scans JPG larges ne sont plus coupés en deux, donc plus de lignes perdues, et les PDF scannés passent par l’OCR même avec poppler installé. « Ouvrir LegatorOCR » crée aussi un dossier `from-legatorocr` qui fait partie de ta bibliothèque : enregistres-y un PDF ou un texte et il rejoint la bibliothèque à la prochaine indexation.
- **Enregistre depuis LegatorOCR directement dans ta bibliothèque** — Quand LegatorOCR est ouvert depuis CartaColibri, son menu Fichier propose maintenant « Enregistrer le PDF dans la bibliothèque CartaColibri ». Le PDF va dans le dossier `from-legatorocr` de ta bibliothèque sans boîte de dialogue (un nom existant reçoit -2, -3, … pour que rien ne soit remplacé) et il est indexé avec le reste. Il faut une version de LegatorOCR qui contient ce nouvel élément de menu ; les plus anciennes marchent toujours, tu enregistres simplement à la main dans ce dossier.
- **Trie la bibliothèque et les résultats par n’importe quelle colonne** — Clique sur un titre de colonne dans la liste de la bibliothèque ou dans les résultats pour trier : nom de A à Z, type, taille (les plus grands d’abord) ou emplacement. Un deuxième clic inverse l’ordre, un troisième rétablit l’ordre d’origine (pour les résultats : par pertinence). La flèche du titre indique le sens, les titres se commandent au clavier (Tab, puis Entrée ou Espace) et les lecteurs d’écran annoncent l’ordre.
- **Ce que LegatorOCR enregistre rejoint seul la bibliothèque, et les documents se renomment** — Les fichiers enregistrés par LegatorOCR dans le dossier `from-legatorocr` de la bibliothèque sont maintenant pris en charge automatiquement : quelques secondes après que le fichier est complet, il est indexé et apparaît dans la liste, et un message dit combien sont arrivés. Plus besoin d’appuyer sur « Actualiser l’index ». Un nouveau bouton Renommer, à côté de « Supprimer la sélection », renomme le fichier lui-même dans son dossier (l’extension est conservée, un nom déjà pris est refusé) ; l’entrée de la bibliothèque et les groupes qui le citent suivent, donc rien n’est réindexé.
- **Lis les lettres manuscrites et ne garde que les événements** — Active « Lire l’écriture manuscrite » (dans le panneau latéral, ou `--handwriting`, ou `CARTACOLIBRI_HANDWRITING=1`) et les photos ou scans de lettres manuscrites vont à ton propre moteur IA, qui regarde l’image et écrit le texte ; ce texte est indexé et interrogeable comme n’importe quel document. Si le modèle ne voit pas les images, l’OCR ordinaire est utilisé. Une nouvelle tâche, Lettres : seulement les événements (`cartacolibri task letters`), écrit ensuite un résumé qui ne garde que ce qui s’est passé — qui, quoi, quand, où — et laisse de côté salutations, sentiments et opinions ; un mot que le modèle n’a pas pu lire reste [illegible] et n’est jamais deviné. Le modèle est le premier que ton moteur liste, ou `COLI_VISION_MODEL`. Pour lire le mieux possible, l’image est d’abord redressée et ses ombres égalisées, les pages hautes sont découpées en bandes qui se chevauchent, chaque page est lue deux fois (améliorée et simple) et les deux lectures sont comparées mot à mot ; les mots douteux sont marqués [?mot], et les noms, nombres et dates ne sont jamais devinés. Le meilleur modèle à vision de ton moteur est choisi tout seul, une liste de noms et de lieux dans `handwriting-words.txt` (un par ligne, dans le dossier de données de CartaColibri) l’aide à les orthographier, `COLI_HANDWRITING_LANG` lui dit la langue, et chaque lecture est gardée : une page n’est jamais lue deux fois. Les images TIFF et BMP marchent aussi, et `COLI_HANDWRITING_QUALITY=fast` échange le soin contre la vitesse. Les images ne vont qu’à un moteur de cet ordinateur ou de ton réseau local (ailleurs, il faut `COLI_ALLOW_CLOUD=1`), une page vide n’est jamais envoyée au modèle, et une page qui échoue à mi-chemin reprend là où elle s’est arrêtée.
- **Écriture manuscrite : les pages penchées, à l’envers ou lignées se lisent mieux** — Une page photographiée de travers est d’abord redressée, les lignes du cahier sont retirées, et la table et les marges vides sont rognées, si bien que l’écriture remplit l’image. Si la première bande ne ressemble pas à du texte, la page est essayée tournée d’un quart, d’un demi et de trois quarts de tour, et la meilleure position est gardée : une photo prise de côté ou un scan passé à l’envers ne revient plus en charabia. Les pages hautes sont coupées entre les lignes de texte, jamais à travers l’une d’elles, et les lectures de chaque bande sont comparées séparément, donc une longue page est vérifiée ligne par ligne. Les noms de `handwriting-words.txt` sont remis à ton orthographe quand la lecture les a écrits sans diacritiques ou avec une lettre de travers, les ș et ț roumains sortent toujours avec la virgule (jamais la cédille), le bavardage du modèle, les répétitions sans fin et les caractères invisibles sont retirés, et la consigne connaît maintenant l’écriture et l’ancienne orthographe de la langue (Kurrent pour l’allemand, vieux roumain). Pour la lecture la plus soignée, mets `COLI_HANDWRITING_QUALITY=max` : une troisième lecture à fort contraste, chacune des trois demandée autrement (lettre par lettre, chiffres et dates d’abord), et un vote.
- **Boutons latéraux pour LegatorOCR, l’historique du chat et la sauvegarde de la bibliothèque ; plus rapide avec les grandes bibliothèques** — Trois nouveaux boutons dans la barre latérale : « Ouvrir LegatorOCR » (déplacé depuis le panneau de la bibliothèque), « Historique du chat » (ouvre le chat sur tes conversations passées) et « Sauvegarde de la bibliothèque ». La fenêtre de sauvegarde télécharge une sauvegarde et peut maintenant aussi en remettre une : choisis le zip, il est vérifié aussitôt et restauré au prochain démarrage de CartaColibri ; d’ici là tu peux annuler. Une bibliothèque de milliers de documents s’ouvre plus vite : la liste construit les 300 premières lignes et en ajoute à mesure que tu fais défiler, et les deux images de la page sont bien plus petites.

## Nouveautés de la 0.2.0-alpha.2

- **L’adresse du moteur fonctionne toute seule** — `http://127.0.0.1:8000` et `http://127.0.0.1:8000/v1` conviennent toutes les deux. CartaColibri lit la liste des modèles sur `/v1/models`, choisit seul le modèle chargé et n’a plus besoin d’une page `/health`. Cela corrige le message « AI engine not running (404) ».
- **Il trouve ton IA tout seul** — CartaColibri cherche un moteur en marche sur cet ordinateur : les réglages propres de Colibri Companion, un fichier de découverte, puis les ports locaux habituels (8000, 8080, 11434, 1234, 8001, 5000). Seules les adresses loopback sont sondées. Ouvre ⚙ pour voir ce qui a été trouvé, ou appuie sur « Lancer Colibri Companion ».
- **État et vitesse en direct** — L’en-tête montre le modèle en cours et s’il a été trouvé automatiquement, actualisé toutes les quelques secondes. Sous chaque réponse, tu vois les tokens utilisés et la vitesse ; sous 3 tokens/s, un conseil te suggère un modèle plus petit. Les requêtes partent vers le moteur une à une.
- **Des pages web depuis la fenêtre d’import** — Dans « Importer des éléments », les flux d’actualités ont laissé la place à web-grab : colle une adresse et enregistre la page en un seul fichier HTML ou MHTML dans ta bibliothèque. Les flux sont toujours là, repliés.
- **Trois boutons dans le navigateur web-grab** — « Save to folder » garde la copie texte dans ta bibliothèque, « Grab website HTML » enregistre la page (Maj+clic pour MHTML), « PDF » l’imprime en PDF. Le PDF est silencieux sous Linux ; sous Windows et macOS, la boîte d’impression s’ouvre et tu choisis « Enregistrer au format PDF ».
- **Les pages enregistrées sont cherchables** — Les fichiers `.mhtml` et `.html` sont indexés avec le bon jeu de caractères : une page enregistrée se retrouve comme n’importe quel document. Les éléments d’une page hébergés sur des adresses privées ne sont jamais téléchargés ni liés.

## Démarrage rapide

Compile-la (ou prends le zip portable) et lance la page locale. Pour les tâches IA, lance aussi le moteur Colibrì avec un modèle adapté à ta RAM (voir sa doc) :

```bash
git clone https://github.com/chiuta/CartaColibri
cd CartaColibri
cargo build --release                       # Rust 1.90+, or use the portable zip
./target/release/cartacolibri serve         # then open http://127.0.0.1:8765/
coli web --model ~/colibri-models/<model>   # Colibrì engine, only for the AI tasks
```

Ou utilise la ligne de commande, sans modèle pour essayer (`--mock` est un repli hors ligne) :

```bash
cartacolibri add ~/Documents
cartacolibri search "contract*" --ext pdf,docx
cartacolibri group set Contracts ~/Documents/contracts
cartacolibri synthesize "payment terms" --group Contracts --save --mock
cartacolibri grab https://example.org/article      # web-grab (command line)
cartacolibri-browser https://example.org           # web-grab (browser)
```

## Plus de commandes

| Commande | Ce qu’elle fait |
|---|---|
| `start [--folder F] [--port N] [--no-open] [--no-serve]` | Démarrage guidé : choisis un dossier, il est indexé et la page web s’ouvre. |
| `doctor` | Vérifie le moteur, l’OCR, les outils PDF, le disque et le port, et donne la solution exacte de chaque problème. |
| `add FOLDER`, `remove FOLDER`, `folders`, `index [FOLDER]`, `problems` | Ajoute ou oublie un dossier (les fichiers ne sont jamais touchés), liste les dossiers, réindexe et liste les fichiers illisibles. |
| `watch [--interval S]` | Garde l’index à jour : rescanne les dossiers toutes les S secondes. |
| `search QUERY [--ext pdf,txt] [--min-kb N] [--max-kb N] [--path P] [--group G] [--mode bm25\|semantic\|hybrid] [--json]` | Cherche dans la bibliothèque. Mots, « phrases », préfixe*, AND/OR/NOT et filtres dans la requête : `ext:pdf` `path:contrats` `size:>1mb` `after:2025-01` `before:2025-06-30` `re:FAC-\d+`. |
| `list [--group G] [--json]`, `group set/list/show/rm/from-search` | Liste les documents ; les groupes sont des ensembles nommés de documents où chercher ou sur lesquels poser des questions. |
| `summarize`, `extract`, `synthesize` (same options as `task`, with `--fields`) | Raccourcis pour les trois tâches principales : résumer chaque document, extraire des champs ou en combiner plusieurs en une réponse. |
| `grab URL`, `bookmarklet` | Enregistre une page web dans la bibliothèque (HTML, MHTML ou PDF) ; le bookmarklet le fait depuis n’importe quel navigateur. |
| `serve [--port N] [--url ENGINE]` | Démarre la page web sur cet ordinateur (http://127.0.0.1:PORT). |
| `completions bash\|zsh\|fish\|powershell`, `import-json FILE` | Affiche un script de complétion par tabulation pour ton shell ; réimporte étiquettes, étoiles, notes et groupes exportés en JSON. |
| `task NAME [request] --group G \| --tag T \| --query Q [--mock] [--verify] [--lang xx] [--save md\|html\|txt]` | les 14 tâches (compare, timeline, glossary, outline, actions, faq, flashcards, quiz, translate, explain, contradictions, summarize, extract, synthesize) ; `--verify` marque les phrases dont le `[S#]` n’est pas appuyé par le texte |
| `chat [--group G] [--since DATE] [--until DATE] [--lang xx] [--fallback]` | questions à la suite sur ta bibliothèque ; réponses citées, ou « introuvable dans tes documents » |
| `tag add/rm/list/show`, `star [--off]`, `note` | ton organisation personnelle, conservée après réindexation |
| `saved add/list/run/rm` | recherches enregistrées / collections intelligentes |
| `recent`, `related PATH` | ce que tu as ouvert récemment ; documents similaires |
| `export [--saved NAME] --format md\|csv\|json\|zip` | partage un groupe, une étiquette ou une recherche enregistrée, avec citations |
| `backup OUT [--index]`, `backup-check ZIP`, `restore ZIP` | sauvegarde en un seul fichier avec sommes de contrôle ; vérifie-la ; restaure-la |
| `verify [--repair]` | vérifie l’index ; avec `--repair`, le reconstruit à partir de tes fichiers |
| `stats`, `timeline` | chiffres sur ta bibliothèque ; documents par mois |
| `import PATH` | favoris `.html`, dossier Obsidian, `.bib`, Pocket/Raindrop `.csv`, Evernote `.enex` |
| `feeds add/list/rm/poll`, `feeds opml-import/opml-export` | abonnements RSS/Atom enregistrés comme notes |
| `webwatch`, `history` | pages web surveillées avec diff ; historique de navigation optionnel |
| `forget PATH… \| --list \| --undo PATH…` | Retire des fichiers de la bibliothèque pour de bon (comme « Supprimer la sélection » dans la page web) : les fichiers eux-mêmes ne sont jamais touchés et une réindexation ne les ramène pas. `--list` les montre, `--undo` les réadmet. |
| `providers [--json]` | Liste les services de chat auxquels te connecter (Ollama, LM Studio, openset-llm, Locally Uncensored, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude, Meta) et ceux qui sont prêts. Utilise-en un avec `--provider NOM[:MODÈLE]` sur `chat`, `task`, `summarize`… ; ceux du cloud demandent aussi `--allow-cloud` et une clé, car tes passages leur sont envoyés. |
| `versus "QUESTION" [--providers mock,colibri,ollama:llama3.2,mistral:MODEL…] [--group G] [--lang xx] [--allow-cloud] [--json]` | Pose la même question à plusieurs modèles sur les mêmes passages et les compare : durée, longueur, citations et combien semblent non étayées, puis chaque réponse. |
| `digest NAME [--every MIN] [--out FILE.md] [--summarize] [--all] [--mail-to ADDR [--sendmail]]` | Relance une recherche enregistrée et ne signale que les documents nouveaux depuis la dernière fois ; peut se répéter, ajouter à un fichier, résumer avec ton IA locale ou enregistrer un fichier e-mail dans le dossier outbox. |
| `entities [--kind email\|url\|money\|date\|phone] [--group G] [--json]` | Tous les e-mails, liens, montants, dates et téléphones de tes documents, avec les documents où ils apparaissent. |
| `compare A B [--json]` | Compare deux documents phrase par phrase : leur ressemblance et ce qui n’est que dans l’un (A et B sont des chemins ou leur fin). |
| `conflicts [--group G] [--json]` | Paires de phrases de documents différents identiques à un nombre ou une date près (500 contre 550) : des candidats à vérifier, pas des verdicts. |
| `dupes [--group G] [--min 0.6] [--json]` | Trouve les documents qui sont des copies ou quasi-copies les uns des autres (exports, brouillons, le même fichier enregistré deux fois), avec leur ressemblance et la part du plus petit contenue dans l’autre. |
| `chronology [--group G] [--limit N] [--json]` | Toutes les phrases datées de la bibliothèque dans l’ordre du temps, avec leur document (dates comme 2025-03-12, 12.03.2025 ou 12/03/2025, jour d’abord ; ou avec un nom de mois dans l’une des 8 langues : 12 mars 2025, 12 March 2025). Le nombre mensuel de documents est `timeline`. |
| `embed [--embed-model M] [--batch 32] [--limit N] [--reset] [--mock] [--json]` | Prépare la recherche par le sens : le modèle d’embeddings de ton moteur local transforme chaque passage en vecteur gardé dans l’index de la bibliothèque. Incrémental (seulement les passages nouveaux ou modifiés), reprenable (`--limit`), et rien ne quitte ta machine. Ensuite `search --mode semantic` ou `--mode hybrid` (mots et sens réunis) trouve des textes qui emploient d’autres mots que ta question. |
| `eval FILE [--modes bm25,semantic,hybrid] [--json]` | Mesure à quel point la recherche trouve ce que tu attends. FILE contient une question par ligne avec les fichiers attendus (`question<TAB>fichier1,fichier2`) ou du JSON (`[{"q": "...", "expect": ["lease.txt"]}]`). Affiche hit@1, hit@5, hit@10 et MRR pour chaque mode, et les questions non trouvées. |
| `topics [--json]` | Regroupe les documents selon leur sujet (leurs mots les plus caractéristiques). |
| `dossier TERM [--json]` | Tout ce que la bibliothèque dit d’un nom ou d’un terme : passages par document, plus les dates et montants trouvés. |
| `changes --since DATE [--json]` | Documents modifiés depuis une date (YYYY, YYYY-MM ou YYYY-MM-DD), les plus récents d’abord. |
| `factcheck FILE\|- [--json]` | Vérifie un texte de toi face à la bibliothèque : chaque phrase est marquée confirmée, en partie, nombres différents ou introuvable, avec la meilleure preuve. |
| `mcp [--url ENGINE] [--mock]` | Serveur MCP via stdio pour que d’autres applications d’IA cherchent, lisent, interrogent, vérifient et demandent des dossiers dans ta bibliothèque (lecture seule). |
| `exam [--n 40] [--group G] [--modes bm25,semantic,hybrid] [--answers N] [--json]` | L’examen propre à la bibliothèque : des questions fabriquées à partir de phrases de tes documents notent chaque mode de recherche, avec une note de 1 à 10 et des conseils. `--answers N` pose aussi N questions au chat et indique à quel point les réponses sont ancrées. |
| `gaps [--group G] [--json]` | Ce qui manque, sans IA : les documents mentionnés mais absents, les trous dans les noms de fichiers numérotés, les mois sans aucun document. |
| `ladder "QUESTION" [--small NAME:MODEL]… [--min 60] [--group G] [--lang xx] [--receipt FILE] [--json]` | Des réponses qui ne montent que jusqu’où il le faut : d’abord hors ligne sans modèle, puis les modèles `--small`, puis le principal ; il dit quel échelon a répondu. |
| `night status`, `night run [--max N] [--minutes M] [--quick]`, `night show PATH`, `night ask "QUESTION"` | L’équipe de nuit : une fiche pour chaque nouveau document (résumé, questions auxquelles il répond, dates, montants, contacts) ; `night ask` répond tout de suite à partir des fiches, sans modèle. |
| `receipt make "QUESTION" [--out FILE]`, `receipt check FILE [--root DIR] [--json]` | Un reçu contient la question, les passages cités et une somme de contrôle SHA-256 de chaque fichier source ; `receipt check` le vérifie sans IA et sans bibliothèque. Ce n’est pas une signature. |
| `standing add NAME "QUESTION"`, `standing list`, `standing rm NAME`, `standing run [NAME] [--every MIN] [--json]` | Questions permanentes : `run` y répond de nouveau et ne signale que ce qui a changé dans la réponse. |
| `devil "STATEMENT" [--group G] [--json]` | L’avocat du diable : ce qui soutient une affirmation et ce qui la contredit (un autre nombre, une négation), avec les documents indépendants de chaque côté. Aucun modèle ; pas un verdict. |
| `xsearch "QUESTION" [--langs hu,de] [--tr "hu: …; de: …"] [--gloss] [--group G] [--json]` | Demande dans une langue, trouve dans toutes : la question est recherchée dans chaque langue de tes documents, traduite par ton moteur ou par toi (`--tr`) ; `--gloss` traduit les passages trouvés. |
| `locate PATH "PASSAGE" [--json]` | Où se trouve un passage sur la page : la page et un rectangle par ligne. Les images nécessitent tesseract, les fichiers PDF avec une couche de texte nécessitent poppler. |
| `hand correct WRONG RIGHT [--hand NAME]`, `hand assign PATH NAME`, `hand forget WRONG`, `hand list`, `hand reread PATH` | Profils d’écriture manuscrite : un mot corrigé sert pour les pages suivantes du même scripteur ; `reread` fait relire un document au prochain `index`. |
| `trail PATH [--json]` | Le fil d’un document : comment il est entré et ce qui lui est arrivé depuis ; les étapes déduites sont marquées comme des suppositions. |
| `lend serve [--port 8766] [--bind 127.0.0.1]`, `lend token`, `lend pending`, `lend approve ID [--only 1,3]`, `lend deny ID` | Permet à un autre CartaColibri de ton réseau d’interroger ta bibliothèque ; seuls les passages que tu approuves sont remis, jamais un fichier ni un chemin de dossier. HTTP simple : utilise-le sur un réseau de confiance. |
| `borrow URL "QUESTION" --token TOKEN [--wait 120] [--json]` | Pose une question à une autre bibliothèque CartaColibri et attend les passages que son propriétaire approuve. |

## Comment ça s’articule

Couche 0 — tes dossiers (lecture seule) → RAG-fetch — index, recherche, groupes → RAG-CARTA — tâches IA via le moteur Colibrì.

## Questions fréquentes

**Que veut dire « local » ?**  
Tout tourne sur ton propre ordinateur : la page, l’index de recherche et le modèle d’IA. Ça marche même sans réseau. Seules exceptions : web-grab, qui télécharge les pages web que tu lui demandes, et la vérification facultative d’une nouvelle version (`cartacolibri doctor --check-update`), qui ne s’exécute que si tu la demandes.

**Mes données sont-elles envoyées quelque part ?**  
Non. Pas de cloud, pas de compte, pas de télémétrie, pas de statistiques d’usage. Le seul trafic qui quitte ta machine est celui que tu demandes explicitement, par exemple les pages web que web-grab récupère ou, avec `cartacolibri doctor --check-update`, une requête à api.github.com (qui voit ton adresse IP) pour chercher une nouvelle version. Détails dans « Confidentialité et sécurité ».

**Colibrì ne tourne pas. Puis-je quand même m’en servir ?**  
Oui. La Bibliothèque et la recherche n’ont jamais besoin de modèle. Pour résumer, extraire et synthétiser, coche **Mode hors ligne (sans modèle)** (`--mock` en ligne de commande) : tu obtiens une réponse simple, construite à partir de tes fichiers, avec citations, mais sans vraie formulation IA. Pour de vraies réponses, lance le moteur Colibrì.

**Qu’est-ce que Colibrì, et en ai-je besoin ?**  
[Colibrì](https://github.com/JustVugg/colibri) est un moteur local distinct qui fait tourner le modèle de langage. Tu n’en as besoin que pour les réponses IA. Choisis un modèle dont le fichier est plus petit que ta RAM libre, et commence par un petit. Vois la doc de Colibrì.

**Quels fichiers peut-elle lire ?**  
Texte et notes (txt, md, rst, log, csv, json, yaml, html, rtf), PDF, fichiers Word, OpenDocument, PowerPoint et Excel (docx, odt, pptx, xlsx), epub et, avec l’OCR activé, images et PDF numérisés. Aussi les e-mails (eml, mbox), calendriers et contacts (ics, vcf), archives zip, tar et tar.gz, feuilles et présentations OpenDocument (ods, odp), et les anciens doc, xls et ppt si antiword, catdoc ou LibreOffice est installé.

**Et les scans et photos de documents ?**  
Active l’OCR (`--ocr`, ou `CARTACOLIBRI_OCR=1`). Il faut `tesseract` installé sur ton ordinateur, plus `pdftoppm` pour les PDF numérisés. La page te prévient quand tesseract manque.

**Comment mettre à jour ?**  
Version portable : télécharge le zip plus récent et décompresse-le. Depuis les sources : `git pull`, puis `cargo build --release`. Tes données dans `~/.cartacolibri` restent en place et l’index se rafraîchit tout seul, uniquement pour ce qui a changé.

**Comment tout supprimer ?**  
Supprime le dossier du programme, puis le dossier d’état `~/.cartacolibri` (ou celui vers lequel pointe `CARTACOLIBRI_HOME`). C’est tout : tes propres documents n’ont jamais été touchés.

**Quelque chose de particulier sous Windows ou macOS ?**  
Le zip portable existe pour les deux, mais Linux est le système le mieux testé. Le navigateur web-grab est compilé en CI pour Windows et macOS et n’y a jamais été lancé à la main. Sous Windows, il a besoin du runtime WebView2. Si ton système te demande de confirmer l’ouverture d’un programme téléchargé, ne confirme que si tu l’as pris sur la page du projet.

**Est-elle stable ?**  
La 0.2.0 est la première version stable : le cœur fonctionne et est testé, et les vérifications automatiques sur GitHub passent sous Linux, Windows et macOS. Le navigateur web-grab n’a toujours jamais été lancé à la main sous Windows ni macOS. Attends-toi à des aspérités, et signale-les-nous.

**Peut-elle chercher par le sens, pas seulement par les mots ?**  
Oui, en option. Lance une fois `cartacolibri embed` : le modèle d’embeddings de ton moteur local transforme chaque passage en nombres, gardés dans ton propre fichier d’index (ensuite seuls les passages nouveaux ou modifiés sont refaits). Puis `search --mode hybrid` (ou `semantic`) trouve un texte même s’il emploie d’autres mots que ta question. Il faut un modèle d’embeddings dans le moteur (pour Ollama : `ollama pull nomic-embed-text`). Sans lui, la recherche par mots marche comme avant. `cartacolibri eval` mesure à quel point chaque mode trouve ce que tu attends.

**Que ne sait-elle pas faire ?**  
Pas d’agents qui agissent seuls, pas de recherche web, pas de comptes utilisateurs, pas d’appli mobile, pas de synchronisation entre ordinateurs. La recherche par mots est exacte, mais les outils d’analyse (conflits, doublons, chronologie, noms et nombres) suivent des règles sur les mots et les nombres, pas une compréhension : ils signalent des points à vérifier, pas des verdicts. Les réponses valent ce que vaut le modèle que tu fais tourner en local. Les 8 traductions n’ont pas été relues par des locuteurs natifs, et le projet est jeune. Les e-mails .msg et .pst ne sont pas lus (exporte-les en .eml ou .mbox), et l’audio et la vidéo ne sont pas transcrits.

**Comment les étiquettes, étoiles et notes survivent-elles à la réindexation ?**  
Elles ne sont pas stockées dans l’index de recherche mais dans un petit fichier à part, `organize.json`, dans ton dossier `<home>`, lié au chemin de chaque document. **Mettre à jour l’index**, une réindexation complète et même **Vérifier/Réparer** (qui reconstruit l’index) n’y touchent pas. Si tu renommes ou déplaces un fichier, il compte comme un nouveau document : les étiquettes restent sur l’ancien chemin.

**Comment sauvegarder et restaurer ?**  
Ouvre **Statistiques** et clique sur **Télécharger la sauvegarde** (coche la case pour inclure l’index), ou lance `cartacolibri backup my.zip`. C’est un seul zip avec sommes de contrôle, qui contient tes étiquettes, notes, groupes, recherches enregistrées et notes importées, jamais tes documents originaux. `cartacolibri backup-check my.zip` le teste et `cartacolibri restore my.zip` remet tout en place. Garde le zip ailleurs que sur cet ordinateur.

**Comment importer des favoris, Obsidian ou Zotero ?**  
Clique sur **Importer** dans la Bibliothèque, ou lance `cartacolibri import CHEMIN`. Il comprend un export de favoris du navigateur (`.html`), un dossier Obsidian, un fichier Zotero/BibTeX `.bib`, des fichiers `.csv` Pocket ou Raindrop et des exports Evernote `.enex`. Chaque élément devient une petite note de ta bibliothèque, que tu peux chercher, étiqueter et citer. Tes originaux sont seulement lus.

**Comment fonctionnent les flux ?**  
Dans **Importer → Flux**, colle une adresse RSS ou Atom et clique sur **Ajouter**. Quand tu cliques sur **Vérifier maintenant** (ou lances `cartacolibri feeds poll`), les nouveaux éléments sont enregistrés comme notes et indexés : tu peux les chercher et les interroger. Rien ne tourne tout seul en arrière-plan. Tu peux importer et exporter tes abonnements en OPML.

**Que fait « vérifier les citations » ?**  
Après la réponse de l’IA, CartaColibri relit chaque phrase. Si une phrase n’a pas de citation `[S#]`, ou si la source citée ne contient pas vraiment ce que dit la phrase, elle est marquée `[unsupported]`. C’est un filet de sécurité rapide, pas une garantie : ouvre la source pour tout ce qui compte.

**Pourquoi une page web a-t-elle été refusée ?**  
web-grab ne récupère que des pages publiques. Les adresses de ta propre machine ou d’un réseau privé (`localhost`, `192.168.x.x`, `10.x.x.x`, etc.) sont refusées, afin qu’une page web ne puisse jamais le piéger pour lire tes services internes. Si tu le veux vraiment, par exemple pour ton propre intranet, lance CartaColibri avec `CARTACOLIBRI_GRAB_LOCAL=1`.

## Quand quelque chose ne va pas

Essaie d’abord `cartacolibri doctor` : il vérifie ton installation et t’indique quoi corriger.

| Symptôme | Cause probable | Que faire |
|---|---|---|
| `cartacolibri: command not found` | Le dossier du programme n’est pas dans ton PATH. | Lance-le avec son chemin complet, par exemple `./target/release/cartacolibri`, ou utilise le lanceur du zip portable. |
| La page ne s’ouvre pas sur `http://127.0.0.1:8765/` | La page locale n’est pas lancée, ou le port est pris. | Lance `cartacolibri start`. Si le port est occupé, lance `cartacolibri serve --port 8766` et ouvre cette adresse. |
| Tu ne sais pas ce qui cloche | Un élément de la configuration manque. | Lance `cartacolibri doctor` : il vérifie la configuration et te dit quoi corriger. |
| Les tâches IA disent ne pas joindre Colibrì | Le moteur Colibrì ne tourne pas, ou écoute sur une autre adresse (par défaut `http://127.0.0.1:8000`). | Lance-le (`coli web --model ~/colibri-models/<model>`) ou donne son adresse avec `--url`. En attendant, coche **Mode hors ligne (sans modèle)**. |
| Les nouveaux fichiers n’apparaissent pas dans la recherche | L’index ne les a pas encore vus. | Clique sur **Mettre à jour l’index** ou lance `cartacolibri index`. `cartacolibri watch` le garde à jour automatiquement. |
| Des fichiers sont listés dans « Fichiers ignorés » | Ils sont corrompus, protégés, non pris en charge ou numérisés. | Lance `cartacolibri problems` pour voir pourquoi. Pour les scans, active l’OCR. |
| Les scans et images ne donnent aucun texte | L’OCR est désactivé ou `tesseract` n’est pas installé. | Installe `tesseract` (et `pdftoppm` pour les PDF) et ajoute `--ocr`, ou définis `CARTACOLIBRI_OCR=1`. |
| La réponse dit NOT FOUND | Les fichiers choisis ne contiennent pas l’information. C’est voulu : elle ne devine jamais. | Vérifie que le bon groupe est sélectionné, reformule la question ou ajoute au groupe les fichiers manquants. |
| Le navigateur web-grab ne s’ouvre pas | Un composant système manque. | Linux : installe `libwebkit2gtk-4.1`. Windows : installe le runtime WebView2. En attendant, `cartacolibri grab URL` fonctionne sans lui. |
| Ton propre script reçoit `403 missing X-Colibri-UI header` | C’est un contrôle de sécurité, pas un bug. | Envoie l’en-tête `X-Colibri-UI: 1` avec chaque appel à `/carta/*`. |
| L’index semble cassé : résultats bizarres, fichiers manquants, une erreur sur la base de données | Le fichier d’index a été endommagé (par exemple par un plantage ou un disque plein) ou n’est plus synchronisé avec tes dossiers. | Ouvre **Statistiques → Vérifier / Réparer**, ou lance `cartacolibri verify --repair`. L’index est reconstruit à partir de tes fichiers ; tes étiquettes, notes et groupes sont conservés. |
| Un fichier a été ignoré car « trop lent » | Sa lecture a dépassé la limite de temps (120 secondes par défaut), en général un PDF énorme ou abîmé, ou un très gros scan. | Augmente la limite, par exemple `CARTACOLIBRI_EXTRACT_TIMEOUT=600`, puis **Mettre à jour l’index**. Ou découpe / réexporte le fichier. La raison s’affiche sous « Fichiers ignorés ». |
| « AI engine not running … (404) » | L’adresse mène à autre chose que le moteur, ou aucun modèle n’est chargé. | Ouvre ⚙, appuie sur « Chercher le moteur » et choisis l’adresse proposée ; `…:8000` et `…:8000/v1` marchent toutes les deux. Vérifie qu’un modèle est chargé dans Colibri Companion. |

## Glossaire en mots simples

- **Index** — Un catalogue des mots présents dans tes fichiers, gardé pour qu’une recherche prenne un clin d’œil au lieu de tout relire.
- **RAG** — « Retrieval-augmented generation » : on trouve d’abord les passages pertinents dans tes fichiers, puis l’IA répond en s’appuyant uniquement sur eux.
- **Citation [S1]** — Un repère comme [S1] ou [S2] dans une réponse. Il renvoie au fichier source d’où vient la phrase, pour que tu puisses vérifier.
- **Groupe** — Une liste nommée de fichiers (un projet, un thème) que tu peux chercher ou interroger encore et encore.
- **Gateway (passerelle)** — La petite adresse web (par défaut `http://127.0.0.1:8000`) par laquelle CartaColibri parle au moteur Colibrì.
- **Instantané (snapshot)** — Une copie HTML enregistrée d’une page web, faite à chaque sauvegarde avec web-grab, pour garder ce qu’elle disait ce jour-là.
- **Watch (surveillance)** — Deux choses : `cartacolibri watch` garde ton index à jour, et `cartacolibri webwatch` récupère à nouveau les pages que tu suis et montre ce qui a changé.

## Confidentialité et sécurité

- **Où sont rangées les choses.** Tout ce que CartaColibri écrit vit dans un seul dossier, `<home>` : par défaut `~/.cartacolibri`, ou le dossier indiqué par `CARTACOLIBRI_HOME`. Dedans : `index.sqlite` (l’index de recherche), `groups.json`, `library/uploads/` (les fichiers que tu envoies), `outputs/` (les résultats que tu as choisi d’enregistrer), `snapshots/` et `web.json` (les pages web enregistrées), `highlights.json`, `watch.json`, `settings.json` et `clip.token` (un secret pour le bookmarklet : ne le partage pas).
- **Tes originaux sont en lecture seule.** CartaColibri lit tes documents et ne les modifie, ne les déplace ni ne les supprime jamais.
- **La page est strictement locale.** Le serveur n’écoute que sur `127.0.0.1` : les autres ordinateurs de ton réseau ne peuvent pas l’atteindre. Il refuse aussi les requêtes dont l’adresse ou l’origine n’est pas locale.
- **L’en-tête `X-Colibri-UI`.** Chaque appel de la page à son propre serveur porte cet en-tête. Une page web visitée dans un autre onglet ne peut pas l’ajouter, donc elle ne peut pas faire contacter l’appli locale par ton navigateur dans ton dos.
- **Rien ne quitte `127.0.0.1`, sauf ce que tu demandes.** Ni télémétrie, ni statistiques, ni cloud. web-grab ne récupère que les adresses que tu lui donnes (et les pages que tu as choisi de surveiller), et `cartacolibri doctor --check-update` ne demande la liste des versions à api.github.com que lorsque tu la lances. Le site de présentation ne charge rien depuis d’autres serveurs non plus.
- **L’historique est désactivé par défaut.** L’historique du navigateur web-grab n’existe que si tu l’actives (`cartacolibri history on`), reste sur ton disque, et `cartacolibri history clear` l’efface.

## État des lieux, sans fard

CartaColibri est en version **0.2** (première version stable) : il fonctionne, mais attends-toi à des aspérités et garde des sauvegardes de ce qui compte. Linux est la plateforme la mieux testée : le navigateur web-grab y est autotesté en CI. Sous **Windows et macOS**, le navigateur est compilé en CI mais n’a **jamais été lancé à la main**. Les vérifications automatiques sur GitHub (CI) passent sous Linux, Windows et macOS. Tes documents ne risquent rien dans tous les cas, puisqu’ils sont seulement lus. Les téléchargements portables pour Linux, Windows et macOS sont sur la page **Releases** de GitHub.

## Sécurité

Tu as trouvé une faille ? Signale-la en privé, comme décrit dans [SECURITY.md](../../SECURITY.md) ; n’ouvre pas d’abord un ticket public. La façon dont le serveur se défend (loopback uniquement, en-tête `X-Colibri-UI`, pas d’adresses privées dans web-grab, originaux en lecture seule) est décrite dans [docs/threat-model.md](../threat-model.md).

## Licence et crédits

CartaColibri est publié sous **licence Apache-2.0**. C’est une implémentation Rust clean-room : elle ne parle au moteur [Colibrì](https://github.com/JustVugg/colibri) (JustVugg, Apache-2.0) que via sa passerelle HTTP publique et n’en contient aucun code. La couche d’index et de recherche suit le comportement décrit dans le manuel public de DocFetcher ; aucun code DocFetcher n’est utilisé. Le navigateur web-grab s’appuie sur la webview du système et ne contient aucun code de Falkon.

**Alexandru-Ionuț Chiuță** · **Alexandru Dumbrava** (co-auteur)

## Plus d’infos

[Documentation complète](../cartacolibri.md) · [README du moteur Colibrì](https://github.com/JustVugg/colibri) · [Contribuer](../../CONTRIBUTING.md) · [📄 Tutoriel PDF illustré](CartaColibri-Tutorial.fr.pdf)

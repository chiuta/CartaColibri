<p align="center"><img src="assets/cartacolibri-logo.png" width="320" alt="CartaColibri — Biblioteca de IA local"></p>

<p align="center"><b>Tus documentos, localizables y explicados — 100 % en local.</b></p>

<p align="center">[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · <b>Español</b> · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)</p>

CartaColibri es una biblioteca de IA local construida sobre el motor Colibrì. Indexa las carpetas que elijas, te permite buscar en ellas al instante y luego pide a un modelo de lenguaje local que resuma, extraiga datos o sintetice grupos de tus archivos, citando siempre el archivo de origen. Nada sale de tu ordenador y tus originales nunca se modifican.

## Tus primeros 5 minutos

No hace falta experiencia. Tres pasos y habrás buscado y resumido tus propios archivos.

1. **Ponlo en marcha.** Descomprime el zip portátil y ejecuta el lanzador, o escribe `cartacolibri start` en un terminal. Tu navegador muestra la página local, `http://127.0.0.1:8765/`.
2. **Añade una carpeta.** En la página abre **Library**, escribe la ruta de una carpeta como `~/Documents` y haz clic en **Add folder**. La primera indexación de una carpeta grande puede tardar unos minutos. Tus archivos solo se leen, nunca se cambian.
3. **Busca y luego pregunta.** Abre **RAG-fetch**, busca una palabra, marca unos cuantos archivos y crea un grupo. Después abre **RAG-CARTA**, elige **Summarize** y haz clic en **Run**. ¿Aún no tienes ningún modelo de IA instalado? Marca **Offline mode (no model)** y pruébalo igualmente.

¿Prefieres el terminal? Los mismos tres pasos:

```bash
cartacolibri start                 # step 1 - leave this window open (use a second one for the rest)
cartacolibri add ~/Documents       # step 2
cartacolibri group set Demo ~/Documents
cartacolibri summarize "main points" --group Demo --mock   # step 3 - --mock = no AI model needed
```

## Qué hace

- **Library** — cada documento local con su ubicación; añade o quita carpetas, sube archivos, visualízalos y, si quieres, guarda el texto del OCR.
- **RAG-fetch** — índice de texto completo incremental al estilo de DocFetcher (palabras, “frases”, prefijo*, AND/OR/NOT, filtros por tipo, tamaño y ubicación) y **grupos** de archivos reutilizables.
- **RAG-CARTA** — tres tareas locales sobre un grupo: **resumir**, **extraer** (tabla o JSON, “NOT FOUND” en lugar de conjeturas) y **sintetizar** (temas, puntos en común, contradicciones). Cada respuesta cita [S1], [S2]… y enumera sus fuentes.
- **Privado por diseño** — sin nube ni telemetría; los originales solo se leen. 27 idiomas: EN, RO, FR, IT, ES, PT, DE, HU, UK, TR, CRH, RU, SR, SK, BG, HR, EL, YI, CS, PL, HY, RUE, SQ, MK, RMY, EO, LA.
- **web-grab** — un pequeño navegador en Rust (clean-room) con pestañas que conoce tu biblioteca: una insignia cuando una página ya está guardada (y cuando ha cambiado), documentos relacionados mientras navegas, guardado con un clic, preguntas a tu Colibrì local sobre una página, o sobre todas las pestañas abiertas, con citas. Un comando y un bookmarklet cubren otros navegadores. Además: 🖍 resaltados guardados con la página, 👁 páginas vigiladas con un diff de lo que cambió (`cartacolibri webwatch`), una instantánea HTML de cada guardado, un historial buscable opcional (`cartacolibri history on`), 🗂📝📊 resumir o extraer entre pestañas, y `?pregunta` en la barra de direcciones para consultar toda tu biblioteca.

## Funciones avanzadas

- **Buscar** — una barra de progreso en vivo durante la indexación; “¿quisiste decir…?” para las erratas, con sugerencias en forma de chips cuando nada coincide; duplicados listados y un motivo claro para cada archivo omitido. Escribe filtros directamente en el cuadro (`ext:pdf`, `path:`, `size:>1mb`, fechas con `after:`/`before:`, expresiones regulares con `re:`), marca **Smart search** para añadir palabras relacionadas y comprueba cuántos resultados tiene cada tipo de archivo.
- **Organizar** — etiquetas, una estrella y una nota privada en cada documento; sobreviven a la reindexación. Consulta documentos relacionados, lo que abriste recientemente y con más frecuencia, y guarda búsquedas como colecciones inteligentes.
- **14 tareas** — comparar, cronología, glosario, esquema, acciones, FAQ, tarjetas de estudio, cuestionario, traducir, explicar, contradicciones, además de resumir, extraer y sintetizar. Marca **verify citations** para señalar las frases que las fuentes no respaldan, y elige el idioma de la respuesta.
- **Chat** — haz preguntas de seguimiento sobre toda tu biblioteca o sobre un solo grupo. Las respuestas citan sus fuentes, o dicen con honestidad “no encontrado en tus documentos” en lugar de adivinar. Cada respuesta muestra una puntuación de **Grounding** y señala las frases o los números que las fuentes no respaldan. Marca “Each question on its own” para no tener memoria, o limita los documentos a un intervalo de tiempo.
- **Compartir y proteger** — exporta un grupo, una etiqueta o una búsqueda como Markdown, CSV, JSON o zip, con citas; una vista Stats con gráficos y una línea de tiempo; una copia de seguridad (Backup) en un solo archivo con sumas de verificación; Check/Repair para el índice.
- **Traer cosas** — importa marcadores del navegador, una carpeta de Obsidian, Zotero/BibTeX, CSV de Pocket/Raindrop o exportaciones de Evernote, y sigue canales RSS/Atom (OPML de entrada y salida): se convierten en notas buscables. También se indexan el correo, el calendario, los subtítulos y los cuadernos.
- **Análisis** — “Conflicts” (misma frase, distinto número o fecha), “Topic map” (burbujas), “What's new” desde una fecha, “Compare 2” documentos, “Names & numbers” (correos, enlaces, importes, fechas, teléfonos), “Dossier” sobre un nombre y “Fact-check my text” contra tu biblioteca.
- **Automatizar y conectar** — `digest` vuelve a ejecutar una búsqueda guardada e informa solo de lo nuevo (repetir, añadir a un archivo, resumir o guardar un archivo de correo); `mcp` permite que otras aplicaciones de IA busquen, lean, pregunten, verifiquen datos y consulten dossiers en tu biblioteca, en modo de solo lectura.
- **Copias y fechas** — “Duplicates” (documentos que son copias o casi copias, con su grado de parecido) y “Chronology” (cada frase con fecha en orden temporal).

## Novedades de la 0.2.0-alpha.13

- **Escritura a mano: las páginas torcidas, del revés y rayadas se leen mejor** — Una página fotografiada en diagonal se endereza primero, las líneas de un cuaderno se eliminan y la mesa y los márgenes vacíos se recortan, de modo que la escritura llene la imagen. Si la primera tira no se lee como un idioma, se prueba la página girada un cuarto, media vuelta y tres cuartos, y se conserva la mejor posición: una foto tomada de lado o un escaneo metido del revés ya no devuelve un sinsentido. Las páginas altas se cortan entre las líneas de texto, nunca por una, y las lecturas de cada tira se comparan por separado, de modo que una página larga se comprueba línea a línea. Los nombres de `handwriting-words.txt` se restituyen a tu ortografía cuando la lectura los escribió sin diacríticos o con una letra errónea, la ș y la ț del rumano salen siempre con coma (nunca con cedilla), se eliminan la palabrería del modelo, las repeticiones interminables y los caracteres invisibles, y el prompt ahora conoce la escritura y la ortografía antigua del idioma (Kurrent para el alemán, rumano antiguo). Para la lectura más cuidadosa define `COLI_HANDWRITING_QUALITY=max`: una tercera lectura de alto contraste, cada una de las tres pedida de forma distinta (letra por letra, cifras y fechas primero), y una votación.

## Novedades de la 0.2.0-alpha.3 a la alpha.12

- **Filtros directamente en el cuadro de búsqueda** — Escribe `ext:pdf`, `path:contracts`, `size:>1mb`, `after:2025-01`, `before:2025-06-30` o `re:INV-\d+` (una expresión regular) junto a tus palabras y los resultados se acotan. Funcionan en la página web, en la línea de comandos y a través de la API.
- **Smart search** — Marca “Smart search” y tu IA local añade algunos sinónimos y palabras relacionadas (como un simple OR, de modo que las coincidencias exactas sigan clasificándose primero). Las palabras adicionales se muestran bajo el cuadro. Sin ningún motor en ejecución, obtienes simplemente la búsqueda normal.
- **Chat de pregunta única** — Marca “Each question on its own” y el chat olvida las preguntas anteriores: cada respuesta procede solo de tus documentos, con sus fuentes.
- **Un servidor MCP para otras aplicaciones de IA** — `cartacolibri mcp` permite que otras aplicaciones de IA busquen en tu biblioteca, lean un documento y hagan preguntas sobre él mediante el Model Context Protocol. Es de solo lectura, se ejecuta en tu ordenador y solo llega a los documentos que la búsqueda ha devuelto.
- **Un resumen periódico de lo nuevo** — `cartacolibri digest NAME` vuelve a ejecutar una búsqueda guardada e informa solo de los documentos que han aparecido desde la última vez. Añade `--every 60` para repetir cada hora, `--out report.md` para añadir a un archivo y `--summarize` para obtener un breve resumen de tu IA local.
- **Saber cuánto fiarse de una respuesta** — Cada respuesta del chat muestra ahora una puntuación de “Grounding”: cuánto de cada frase se encuentra realmente en las fuentes que cita, con las frases que conviene volver a comprobar y los números que no aparecen en ninguna fuente.
- **Compara dos documentos y consulta cada nombre y número** — Marca dos documentos y pulsa “Compare 2” para ver, frase por frase, qué difiere entre dos versiones. “Names & numbers” enumera cada correo, enlace, importe, fecha y número de teléfono de tu biblioteca, y dónde aparece. En la línea de comandos: `compare` y `entities`.
- **Detecta contradicciones, mira el mapa de temas, sigue lo que cambió** — “Conflicts” enumera frases de documentos distintos que coinciden salvo por un número o una fecha (500 frente a 550). “Topic map” agrupa tus documentos según de qué tratan. “What's new” enumera lo que cambió desde una fecha. En la línea de comandos: `conflicts`, `topics`, `changes --since`.
- **Verifica los datos de tu propio texto contra tu biblioteca** — Pega un borrador en “Fact-check my text” y cada frase se marca como respaldada, parcialmente respaldada, números distintos o no encontrada, con la mejor evidencia de tus documentos. “Dossier” reúne todo lo que tu biblioteca dice sobre un nombre o un término, con sus fechas e importes. Otras aplicaciones de IA obtienen ambos a través del servidor MCP.
- **Pregunta sobre un intervalo de tiempo y recibe resúmenes como archivo de correo** — En el chat, elige “Documents from … to …” y la respuesta procede solo de documentos modificados en ese periodo (CLI: `chat --since --until`). El mapa de temas es ahora una imagen de burbujas en las que puedes hacer clic. `digest --mail-to you@example.org` guarda además cada informe como archivo de correo en la carpeta de salida; añade `--sendmail` para entregarlo al programa de correo de tu propio ordenador. Nada más sale de tu ordenador.
- **Conecta los servicios de chat que conoces y compáralos** — `cartacolibri providers` enumera Ollama, LM Studio, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude y Meta; `--provider NAME:MODEL` usa uno en el chat y las tareas, y `versus` hace a varios la misma pregunta sobre los mismos pasajes. Los servicios en la nube necesitan `--allow-cloud` y una clave, porque tus pasajes se les envían.
- **Historial del chat y un botón hacia el navegador web-grab** — Bajo el chat hay ahora una lista de tus conversaciones anteriores: búscalas, abre una para leerla y seguir donde lo dejaste, elimina una o todas. Solo se guardan en tu navegador. En “Bring things in” un nuevo botón abre el navegador web-grab sobre la misma biblioteca. También puedes guardar todo el historial como un único archivo e importarlo de nuevo; es el mismo formato abierto que usa Colibri Companion ([docs/CHAT-HISTORY.md](../CHAT-HISTORY.md)).
- **OCR con LegatorOCR, “Delete selected”, motivos de omisión legibles** — Los escaneos y las fotos ahora pueden leerse mediante LegatorOCR, el mismo programa que usa Colibri Companion (tesseract sigue funcionando). Un nuevo botón “Delete selected”, `cartacolibri forget` y una ✕ junto a los archivos omitidos los sacan de la biblioteca para siempre, sin tocar los archivos. Los motivos por los que se omitió un archivo ahora aparecen en tu idioma, y el límite de tamaño de 80 MB puede aumentarse con CARTACOLIBRI_MAX_FILE_MB.
- **Encuentra copias y lee tu biblioteca como una línea de tiempo** — “Duplicates” enumera documentos que son copias o casi copias entre sí, con su grado de parecido. “Chronology” coloca cada frase con fecha de tu biblioteca en orden temporal, con el documento del que procede. En la línea de comandos: `dupes`, `chronology`.
- **Busca por significado, mide tu búsqueda, más formatos** — `embed` prepara la búsqueda por significado con el modelo de embeddings de tu motor local; `search --mode hybrid` encuentra entonces textos que usan otras palabras que tu pregunta, y `eval` mide lo bien que cada modo encuentra lo que esperas. Nuevos formatos: tar y tar.gz, hojas y presentaciones de OpenDocument, archivos de Office con macros, y los antiguos doc, xls y ppt mediante antiword, catdoc o LibreOffice. Las herramientas de toda la biblioteca (nombres y números, copias, conflictos, temas) pasaron de minutos a menos de un segundo en 20 000 documentos, y los filtros ahora ven toda la biblioteca.
- **Botones que dicen la verdad, y se acabó el corte a los 10 minutos** — “Open the web-grab browser” ahora comprueba que el navegador se abrió de verdad y, si no, muestra el motivo que dio. Un nuevo botón “Open LegatorOCR” junto a las opciones de OCR abre la ventana de LegatorOCR. Una tarea o un chat largo (un modelo grande sobre un grupo grande puede tardar muchos minutos) ya no lo corta la página a los 10 minutos con “The operation was aborted”: solo cuenta el propio límite del motor, y un temporizador muestra cuánto tiempo lleva en marcha.
- **LegatorOCR encuentra su camino y lee enteros los escaneos anchos** — CartaColibri ahora busca LegatorOCR a su lado, en una carpeta `App` y en las carpetas de una descarga descomprimida, y detecta una copia que añadas sin reiniciar. Los escaneos JPG anchos ya no se cortan en dos, así que no se pierden líneas, y los PDF escaneados se leen mediante OCR incluso cuando poppler está instalado. “Open LegatorOCR” también crea una carpeta `from-legatorocr` que pertenece a tu biblioteca: guarda allí un PDF o un texto y se une a la biblioteca en la siguiente indexación.
- **Guarda desde LegatorOCR directamente en tu biblioteca** — Cuando LegatorOCR se abre desde CartaColibri, su menú File ofrece ahora “Save PDF to the CartaColibri library”. El PDF va a la carpeta `from-legatorocr` de tu biblioteca sin cuadro de diálogo de archivo (a un nombre ya existente se le añade -2, -3, … para que nada se reemplace) y se indexa con el resto. Esto requiere una compilación de LegatorOCR que contenga la nueva entrada de menú; las anteriores siguen funcionando, solo que guardas a mano en esa carpeta.
- **Ordena la biblioteca y los resultados por cualquier columna** — Haz clic en el encabezado de una columna en la lista de la biblioteca o en los resultados de búsqueda para ordenar: nombre de la A a la Z, tipo, tamaño (el mayor primero) o ubicación. Un segundo clic invierte el orden, un tercero restablece el orden original (para los resultados: por relevancia). La flecha del encabezado muestra la dirección, los encabezados funcionan con el teclado (Tab y luego Intro o Espacio) y los lectores de pantalla anuncian el orden.
- **Lo que guarda LegatorOCR se une solo a la biblioteca, y puedes renombrar documentos** — Los archivos guardados por LegatorOCR en la carpeta `from-legatorocr` de la biblioteca se recogen ahora automáticamente: a los pocos segundos de completarse el archivo, se indexa y aparece en la lista, y un mensaje dice cuántos llegaron. No hace falta pulsar “Update index”. Un nuevo botón Rename junto a Delete selected renombra el propio archivo en su carpeta (se conserva la extensión, se rechaza un nombre ya ocupado) y la entrada de la biblioteca y cualquier grupo que lo incluya lo siguen, de modo que no se reindexa nada.
- **Lee cartas manuscritas y conserva solo los hechos** — Activa “Read handwriting” (en el panel lateral, o `--handwriting`, o `CARTACOLIBRI_HANDWRITING=1`) y las fotos o escaneos de cartas manuscritas se envían a tu propio motor de IA, que mira la imagen y escribe el texto; ese texto se indexa y es buscable como cualquier documento. Si el modelo no puede ver imágenes, se usa el OCR ordinario. Una nueva tarea, Letters: events only (`cartacolibri task letters`), escribe entonces un resumen que conserva solo lo que ocurrió —quién, qué, cuándo, dónde— y omite saludos, sentimientos y opiniones; una palabra que el modelo no pudo leer queda como [illegible] y nunca se adivina. El modelo es el primero que enumera tu motor, o `COLI_VISION_MODEL`. Para leer lo mejor posible, la imagen se endereza primero y se igualan sus sombras, las páginas altas se cortan en tiras solapadas, cada página se lee dos veces (mejorada y normal) y las dos lecturas se comparan palabra por palabra; las palabras dudosas se marcan [?word], y los nombres, números y fechas nunca se adivinan. El mejor modelo de visión que enumera tu motor se elige solo, una lista de nombres y lugares en `handwriting-words.txt` (uno por línea, en la carpeta de datos de CartaColibri) ayuda al modelo a escribirlos, `COLI_HANDWRITING_LANG` le indica el idioma, y cada lectura se conserva para que una página nunca se lea dos veces. También funcionan las imágenes TIFF y BMP, y `COLI_HANDWRITING_QUALITY=fast` cambia cuidado por velocidad. Las imágenes van solo a un motor de este ordenador o de tu red local (en cualquier otro sitio hace falta `COLI_ALLOW_CLOUD=1`), una página en blanco nunca se envía al modelo, y una página que falla a medias se reanuda donde se quedó.

## Novedades de la 0.2.0-alpha.2

- **La dirección del motor simplemente funciona** — `http://127.0.0.1:8000` y `http://127.0.0.1:8000/v1` valen ambas. CartaColibri lee la lista de modelos de `/v1/models`, elige por sí mismo el modelo cargado y ya no necesita una página `/health`. Eso corrige el mensaje “AI engine not running (404)”.
- **Encuentra tu IA por sí mismo** — CartaColibri busca un motor en ejecución en este ordenador: los ajustes propios de Colibri Companion, un archivo de descubrimiento y luego los puertos locales habituales (8000, 8080, 11434, 1234, 8001, 5000). Solo se sondean direcciones de loopback. Abre ⚙ para ver lo que se encontró, o pulsa “Start Colibri Companion”.
- **Estado y velocidad en vivo** — El encabezado muestra el modelo en ejecución y si se encontró automáticamente, actualizado cada pocos segundos. Bajo cada respuesta ves los tokens usados y la velocidad; por debajo de 3 tokens/s recibes una sugerencia de elegir un modelo más pequeño. Las peticiones van al motor de una en una.
- **Páginas web desde el cuadro de importación** — En “Bring things in” los canales de noticias dieron paso a web-grab: pega una dirección y guarda la página como un único archivo HTML o MHTML autocontenido en tu biblioteca. Los canales siguen ahí, plegados.
- **Tres botones en el navegador web-grab** — “Save to folder” guarda la copia de texto en tu biblioteca, “Grab website HTML” guarda la página (Mayús+clic para MHTML), “PDF” la imprime a PDF. El PDF es silencioso en Linux; en Windows y macOS se abre el cuadro de impresión y eliges “Guardar como PDF”.
- **Las páginas guardadas son buscables** — Los archivos `.mhtml` y `.html` se indexan con el juego de caracteres correcto, de modo que una página guardada se encuentra como cualquier documento. Las partes de una página que residen en direcciones privadas nunca se descargan ni se enlazan.

## Inicio rápido

Compílalo (o descarga el zip portátil) y arranca la página local. Para las tareas de IA ejecuta también el motor Colibrì con un modelo que quepa en tu RAM (consulta su documentación):

```bash
git clone https://github.com/chiuta/CartaColibri
cd CartaColibri
cargo build --release                       # Rust 1.90+, or use the portable zip
./target/release/cartacolibri serve         # then open http://127.0.0.1:8765/
coli web --model ~/colibri-models/<model>   # Colibrì engine, only for the AI tasks
```

O usa la línea de comandos, sin necesidad de ningún modelo para probar (`--mock` es una alternativa sin conexión):

```bash
cartacolibri add ~/Documents
cartacolibri search "contract*" --ext pdf,docx
cartacolibri group set Contracts ~/Documents/contracts
cartacolibri synthesize "payment terms" --group Contracts --save --mock
cartacolibri grab https://example.org/article      # web-grab (command line)
cartacolibri-browser https://example.org           # web-grab (browser)
```

## Más comandos

| Comando | Qué hace |
|---|---|
| `start [--folder F] [--port N] [--no-open] [--no-serve]` | Inicio guiado: elige una carpeta, indexa, abre la página web. |
| `doctor` | Comprueba el motor, el OCR, las herramientas de PDF, el disco y el puerto, e imprime la solución exacta para cada problema. |
| `add FOLDER`, `remove FOLDER`, `folders`, `index [FOLDER]`, `problems` | Registra u olvida una carpeta (los archivos nunca se tocan), enumera las carpetas, reindexa y enumera los archivos que no se pudieron leer. |
| `watch [--interval S]` | Mantiene el índice al día: vuelve a explorar las carpetas cada S segundos. |
| `search QUERY [--ext pdf,txt] [--min-kb N] [--max-kb N] [--path P] [--group G] [--mode bm25\|semantic\|hybrid] [--json]` | Busca en la biblioteca. Palabras, "frases", prefijo*, AND/OR/NOT, y filtros directamente en la consulta: `ext:pdf` `path:contracts` `size:>1mb` `after:2025-01` `before:2025-06-30` `re:INV-\d+`. |
| `list [--group G] [--json]`, `group set/list/show/rm/from-search` | Enumera documentos; los grupos son conjuntos de documentos con nombre sobre los que puedes buscar o preguntar. |
| `summarize`, `extract`, `synthesize` (same options as `task`, with `--fields`) | Atajos para las tres tareas principales: resumir cada documento, extraer campos o combinar varios en una sola respuesta. |
| `grab URL`, `bookmarklet` | Guarda una página web en la biblioteca (HTML, MHTML o PDF); el bookmarklet lo hace desde cualquier navegador. |
| `serve [--port N] [--url ENGINE]` | Inicia la página web en este ordenador (http://127.0.0.1:PORT). |
| `completions bash\|zsh\|fish\|powershell`, `import-json FILE` | Imprime un script de autocompletado con tabulador para tu shell; reimporta etiquetas, estrellas, notas y grupos exportados como JSON. |
| `task NAME [request] --group G \| --tag T \| --query Q [--mock] [--verify] [--lang xx] [--save md\|html\|txt]` | las 14 tareas (compare, timeline, glossary, outline, actions, faq, flashcards, quiz, translate, explain, contradictions, summarize, extract, synthesize); `--verify` marca las frases cuyo `[S#]` el texto no respalda |
| `chat [--group G] [--since DATE] [--until DATE] [--lang xx] [--fallback]` | preguntas de varios turnos sobre tu biblioteca; las respuestas se citan, o dicen “not found in your documents” |
| `tag add/rm/list/show`, `star [--off]`, `note` | tu propia organización, conservada a través de la reindexación |
| `saved add/list/run/rm` | búsquedas guardadas / colecciones inteligentes |
| `recent`, `related PATH` | lo que abriste hace poco; documentos similares |
| `export [--saved NAME] --format md\|csv\|json\|zip` | comparte un grupo, una etiqueta o una búsqueda guardada con citas |
| `backup OUT [--index]`, `backup-check ZIP`, `restore ZIP` | copia de seguridad en un solo archivo con sumas de verificación; compruébala; restáurala |
| `verify [--repair]` | comprueba el índice; con `--repair`, lo reconstruye a partir de tus archivos |
| `stats`, `timeline` | cifras sobre tu biblioteca; documentos por mes |
| `import PATH` | marcadores `.html`, carpeta de Obsidian, `.bib`, `.csv` de Pocket/Raindrop, `.enex` de Evernote |
| `feeds add/list/rm/poll`, `feeds opml-import/opml-export` | suscripciones RSS/Atom guardadas como notas |
| `webwatch`, `history` | páginas web vigiladas con un diff; historial de navegación opcional |
| `forget PATH… \| --list \| --undo PATH…` | Saca archivos de la biblioteca para siempre (igual que “Delete selected” en la página web): los archivos en sí nunca se tocan y una reindexación no los devuelve. `--list` los muestra, `--undo` los readmite. |
| `providers [--json]` | Enumera los servicios de chat que puedes conectar (Ollama, LM Studio, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude, Meta) y cuáles están listos. Usa uno con `--provider NAME[:MODEL]` en `chat`, `task`, `summarize`…; los de la nube necesitan además `--allow-cloud` y una clave, porque tus pasajes se les envían. |
| `versus "QUESTION" [--providers mock,colibri,ollama:llama3.2,mistral:MODEL…] [--group G] [--lang xx] [--allow-cloud] [--json]` | Hace a varios modelos la misma pregunta sobre los mismos pasajes y los compara: tiempo, longitud, citas y cuántas citas parecen no respaldadas, y luego cada respuesta. |
| `digest NAME [--every MIN] [--out FILE.md] [--summarize] [--all] [--mail-to ADDR [--sendmail]]` | Vuelve a ejecutar una búsqueda guardada e informa solo de los documentos nuevos desde la última vez; repite, añade a un archivo, resume con tu IA local o guarda un archivo de correo en la carpeta de salida. |
| `entities [--kind email\|url\|money\|date\|phone] [--group G] [--json]` | Cada correo, enlace, importe, fecha y número de teléfono que mencionan tus documentos, con los documentos en los que aparecen. |
| `compare A B [--json]` | Compara dos documentos frase por frase: cuánto se parecen y qué está solo en uno de ellos (A y B son rutas o sus terminaciones). |
| `conflicts [--group G] [--json]` | Pares de frases de documentos distintos que coinciden salvo por un número o una fecha (500 frente a 550): candidatos para revisar, no veredictos. |
| `dupes [--group G] [--min 0.6] [--json]` | Encuentra documentos que son copias o casi copias entre sí (exportaciones, borradores, el mismo archivo guardado dos veces), con su grado de parecido y cuánto del más pequeño está dentro del otro. |
| `chronology [--group G] [--limit N] [--json]` | Cada frase con fecha de la biblioteca en orden temporal, con el documento del que procede (fechas como 2025-03-12, 12.03.2025 o 12/03/2025, primero el día; o con un nombre de mes en cualquiera de los 8 idiomas: 12 March 2025, 12 martie 2025). El recuento mensual de documentos es `timeline`. |
| `embed [--embed-model M] [--batch 32] [--limit N] [--reset] [--mock] [--json]` | Prepara la búsqueda por significado: el modelo de embeddings de tu motor local convierte cada pasaje en un vector almacenado en el propio índice de la biblioteca. Incremental (solo pasajes nuevos o modificados), reanudable (`--limit`), y nada sale de tu máquina. Después `search --mode semantic` o `--mode hybrid` (palabras y significado fusionados) encuentra textos que usan otras palabras que tu pregunta. |
| `eval FILE [--modes bm25,semantic,hybrid] [--json]` | Mide lo bien que la búsqueda encuentra lo que esperas. FILE tiene una pregunta por línea con los archivos esperados (`question<TAB>file1,file2`) o es JSON (`[{"q": "...", "expect": ["lease.txt"]}]`). Imprime hit@1, hit@5, hit@10 y MRR para cada modo, y las preguntas que no se encontraron. |
| `topics [--json]` | Agrupa los documentos según de qué tratan (sus palabras más características). |
| `dossier TERM [--json]` | Todo lo que la biblioteca dice sobre un nombre o un término: pasajes por documento, más las fechas e importes hallados en ellos. |
| `changes --since DATE [--json]` | Documentos modificados desde una fecha (YYYY, YYYY-MM o YYYY-MM-DD), los más recientes primero. |
| `factcheck FILE\|- [--json]` | Comprueba un texto tuyo contra la biblioteca: cada frase se marca como respaldada, parcial, números distintos o no encontrada, con la mejor evidencia. |
| `mcp [--url ENGINE] [--mock]` | Servidor MCP por stdio para que otras aplicaciones de IA puedan buscar, leer, preguntar, verificar datos y consultar dossiers en tu biblioteca (solo lectura). |

## Cómo encaja todo

Capa 0 — tus carpetas (solo lectura) → RAG-fetch — índice, búsqueda, grupos → RAG-CARTA — tareas de IA a través del motor Colibrì.

## Preguntas frecuentes

**¿Qué significa “local”?**  
Todo se ejecuta en tu propio ordenador: la página, el índice de búsqueda y el modelo de IA. Funciona con el cable de red desenchufado. La única excepción es web-grab, que descarga las páginas web que le pides.

**¿Se envían mis datos a algún sitio?**  
No. No hay nube, ni cuenta, ni telemetría, ni analítica. El único tráfico que sale de tu máquina son las páginas web que pides explícitamente a web-grab que descargue. Los detalles están en “Privacidad y seguridad”.

**Colibrì no se está ejecutando. ¿Puedo usarlo igualmente?**  
Sí. La Library y la búsqueda nunca necesitan un modelo. Para resumir, extraer y sintetizar, marca **Offline mode (no model)** (`--mock` en la línea de comandos): obtienes una respuesta sencilla construida a partir de tus archivos, con citas, pero sin redacción real de IA. Para respuestas reales, inicia el motor Colibrì.

**¿Qué es Colibrì y lo necesito?**  
[Colibrì](https://github.com/JustVugg/colibri) es un motor local independiente que ejecuta el modelo de lenguaje. Solo lo necesitas para las respuestas de IA. Elige un modelo cuyo archivo sea menor que tu RAM libre y empieza con uno pequeño. Consulta la documentación del propio Colibrì.

**¿Qué archivos puede leer?**  
Texto y notas (txt, md, rst, log, csv, json, yaml, html, rtf), PDF, archivos de Word, OpenDocument, PowerPoint y Excel (docx, odt, pptx, xlsx), epub y, con el OCR activado, imágenes y PDF escaneados. También correo (eml, mbox), calendarios y contactos (ics, vcf), archivos zip, tar y tar.gz, hojas y presentaciones de OpenDocument (ods, odp), y los antiguos archivos doc, xls y ppt cuando están instalados antiword, catdoc o LibreOffice.

**¿Y los escaneos y las fotos de documentos?**  
Activa el OCR (`--ocr`, o `CARTACOLIBRI_OCR=1`). Necesita `tesseract` instalado en tu ordenador, además de `pdftoppm` para los PDF escaneados. La página te avisa cuando falta tesseract.

**¿Cómo se actualiza?**  
Versión portátil: descarga el zip más reciente y descomprímelo. Desde el código fuente: `git pull` y luego `cargo build --release`. Tus datos en `~/.cartacolibri` se quedan donde están y el índice se actualiza solo, únicamente para lo que cambió.

**¿Cómo lo elimino todo?**  
Borra la carpeta del programa y luego borra la carpeta de estado `~/.cartacolibri` (o donde apunte `CARTACOLIBRI_HOME`). Eso es todo: tus propios documentos nunca se tocaron.

**¿Algo especial en Windows o macOS?**  
El zip portátil existe para ambos, pero Linux es el sistema mejor probado. El navegador web-grab se compila en la CI para Windows y macOS y nunca se ha ejecutado a mano allí. Windows necesita para él el runtime WebView2. Si tu sistema te pide confirmar la apertura de un programa descargado, confirma solo si lo obtuviste de la página del proyecto.

**¿Por qué “alpha”?**  
Porque es joven: el núcleo funciona y está probado, pero no en todos los sistemas, y las comprobaciones automáticas en GitHub todavía no están verificadas. Espera asperezas y cuéntanoslas.

**¿Puede buscar por significado, no solo por palabras?**  
Sí, opcionalmente. Ejecuta `cartacolibri embed` una vez: el modelo de embeddings de tu motor local convierte cada pasaje en números, almacenados en tu propio archivo de índice (después solo se rehacen los pasajes nuevos o modificados). Luego `search --mode hybrid` (o `semantic`) encuentra un texto aunque use otras palabras que tu pregunta. Necesita un modelo de embeddings en el motor (para Ollama: `ollama pull nomic-embed-text`). Sin él, la búsqueda por palabras funciona exactamente como antes. `cartacolibri eval` mide lo bien que cada modo encuentra lo que esperas.

**¿Qué no puede hacer?**  
No tiene agentes que actúen por su cuenta, ni búsqueda en la web, ni cuentas de usuario, ni aplicación para el móvil, ni sincronización entre ordenadores. La búsqueda por palabras es exacta, pero las herramientas de análisis (conflictos, duplicados, cronología, nombres y números) usan reglas de palabras y números, no comprensión: señalan cosas que revisar, no son veredictos. Las respuestas valen tanto como el modelo que ejecutes en local. Las 8 traducciones no fueron revisadas por hablantes nativos, y el proyecto es alpha. El correo en .msg y .pst no se lee (expórtalo a .eml o .mbox), y el audio y el vídeo no se transcriben.

**¿Cómo sobreviven las etiquetas, las estrellas y las notas a la reindexación?**  
No se almacenan en el índice de búsqueda. Viven en un pequeño archivo propio, `organize.json`, en tu carpeta `<home>`, vinculadas a la ruta de cada documento. Así que **Update index**, una reindexación completa e incluso **Check/Repair** (que reconstruye el índice) las dejan intactas. Si renombras o mueves un archivo, cuenta como un documento nuevo, de modo que las etiquetas se quedan con la ruta antigua.

**¿Cómo hago copias de seguridad y las restauro?**  
Abre **Stats** y pulsa **Download a backup** (marca la casilla para incluir el índice), o ejecuta `cartacolibri backup my.zip`. Es un único zip con sumas de verificación, que contiene tus etiquetas, notas, grupos, búsquedas guardadas y notas importadas, nunca tus documentos originales. `cartacolibri backup-check my.zip` lo comprueba, y `cartacolibri restore my.zip` lo devuelve todo a su sitio. Guarda el zip en un lugar distinto de este ordenador.

**¿Cómo importo marcadores, Obsidian o Zotero?**  
Haz clic en **Bring things in** en la Library, o ejecuta `cartacolibri import PATH`. Entiende una exportación de marcadores del navegador (`.html`), una carpeta bóveda de Obsidian, un archivo `.bib` de Zotero/BibTeX, archivos `.csv` de Pocket o Raindrop y exportaciones `.enex` de Evernote. Cada elemento se convierte en una pequeña nota en tu biblioteca que puedes buscar, etiquetar y citar. Tus originales solo se leen.

**¿Cómo funcionan los canales?**  
En **Bring things in → News feeds**, pega una dirección RSS o Atom y pulsa **Subscribe**. Cuando pulsas **Check now** (o ejecutas `cartacolibri feeds poll`), los elementos nuevos se guardan como notas y se indexan, de modo que puedes buscarlos y preguntar sobre ellos. Nada se ejecuta en segundo plano por sí solo. Puedes importar y exportar tus suscripciones como OPML.

**¿Qué hace “verify citations”?**  
Después de que la IA responda, CartaColibri vuelve a leer cada frase. Si una frase no tiene cita `[S#]`, o la fuente citada no contiene realmente lo que dice la frase, se marca como `[unsupported]`. Es una red de seguridad rápida, no una garantía: abre igualmente la fuente para todo lo importante.

**¿Por qué se rechazó una página web?**  
web-grab solo descarga páginas públicas. Las direcciones de tu propia máquina o de la red privada (`localhost`, `192.168.x.x`, `10.x.x.x` y similares) se rechazan, de modo que una página web nunca pueda engañarlo para que lea tus servicios internos. Si realmente lo quieres, por ejemplo para tu propia intranet, inicia CartaColibri con `CARTACOLIBRI_GRAB_LOCAL=1`.

## Cuando algo sale mal

Prueba primero `cartacolibri doctor`: comprueba tu configuración y te dice qué corregir.

| Síntoma | Causa probable | Qué hacer |
|---|---|---|
| `cartacolibri: command not found` | La carpeta del programa no está en tu PATH. | Ejecútalo con su ruta completa, por ejemplo `./target/release/cartacolibri`, o usa el lanzador del zip portátil. |
| La página no se abre en `http://127.0.0.1:8765/` | La página local no se está ejecutando, o el puerto está ocupado. | Ejecuta `cartacolibri start`. Si el puerto está ocupado, ejecuta `cartacolibri serve --port 8766` y abre esa dirección. |
| No sabes qué falla | Falta algo en la configuración. | Ejecuta `cartacolibri doctor`: comprueba la configuración y te dice qué corregir. |
| Las tareas de IA dicen que no pueden llegar a Colibrì | El motor Colibrì no se está ejecutando, o escucha en otra dirección (por defecto `http://127.0.0.1:8000`). | Inícialo (`coli web --model ~/colibri-models/<model>`), o pasa su dirección con `--url`. Mientras tanto marca **Offline mode (no model)**. |
| Los archivos nuevos no aparecen en la búsqueda | El índice aún no los ha visto. | Haz clic en **Update index**, o ejecuta `cartacolibri index`. `cartacolibri watch` lo mantiene al día automáticamente. |
| Algunos archivos aparecen en “Files skipped” | Están corruptos, protegidos, no son compatibles o son escaneos. | Ejecuta `cartacolibri problems` para ver por qué. Para los escaneos, activa el OCR. |
| Los escaneos y las imágenes no dan texto | El OCR está desactivado, o `tesseract` no está instalado. | Instala `tesseract` (y `pdftoppm` para los PDF) y añade `--ocr`, o define `CARTACOLIBRI_OCR=1`. |
| La respuesta dice NOT FOUND | Los archivos elegidos no lo contienen. Es a propósito: nunca adivina. | Comprueba que esté seleccionado el grupo correcto, reformula la pregunta, o añade al grupo los archivos que faltan. |
| El navegador web-grab no se abre | Falta un componente del sistema. | Linux: instala `libwebkit2gtk-4.1`. Windows: instala el runtime WebView2. Mientras tanto `cartacolibri grab URL` funciona sin él. |
| Tu propio script recibe `403 missing X-Colibri-UI header` | Es una comprobación de seguridad, no un error. | Envía la cabecera `X-Colibri-UI: 1` con cada llamada a `/carta/*`. |
| El índice parece roto: resultados extraños, archivos que faltan, un error sobre la base de datos | El archivo del índice se dañó (por ejemplo por un fallo o un disco lleno), o se desincronizó de tus carpetas. | Abre **Stats**, pulsa **Check the index** y luego **Repair the index**, o ejecuta `cartacolibri verify --repair`. Reconstruye el índice a partir de tus archivos; tus etiquetas, notas y grupos se conservan. |
| Un archivo se omitió por ser “too slow” | Leerlo tardó más que el límite de tiempo (por defecto 120 segundos), normalmente un PDF enorme o dañado o un escaneo muy grande. | Aumenta el límite, por ejemplo `CARTACOLIBRI_EXTRACT_TIMEOUT=600`, y luego **Update index**. O divide / vuelve a exportar el archivo. El motivo se muestra en “Files skipped”. |
| “AI engine not running … (404)” | La dirección apunta a algo que no es el motor, o no hay ningún modelo cargado. | Abre ⚙, pulsa “Find the engine” y elige la dirección que enumera; valen tanto `…:8000` como `…:8000/v1`. Asegúrate de que haya un modelo cargado en Colibri Companion. |

## Glosario en palabras sencillas

- **Index** — Un catálogo de las palabras que hay dentro de tus archivos, que se mantiene para que las búsquedas tarden un parpadeo en lugar de volver a leerlo todo.
- **RAG** — “Retrieval-augmented generation” (generación aumentada por recuperación): primero se encuentran los pasajes relevantes en tus archivos y luego se deja que la IA responda usando solo esos.
- **Citation [S1]** — Una marca como [S1] o [S2] en una respuesta. Señala el archivo de origen del que procede la frase, para que puedas comprobarlo.
- **Group** — Una lista con nombre de archivos (un proyecto, un tema) sobre la que puedes buscar o preguntar una y otra vez.
- **Gateway** — La pequeña dirección web (por defecto `http://127.0.0.1:8000`) a través de la cual CartaColibri habla con el motor Colibrì.
- **Snapshot** — Una copia HTML guardada de una página web, hecha cada vez que la guardas con web-grab, para que conserves lo que decía ese día.
- **Watch** — Dos cosas: `cartacolibri watch` mantiene tu índice al día, y `cartacolibri webwatch` vuelve a descargar las páginas que sigues y muestra lo que cambió.

## Privacidad y seguridad

- **Dónde se guardan las cosas.** Todo lo que escribe CartaColibri vive en una sola carpeta, `<home>`: por defecto `~/.cartacolibri`, o la carpeta indicada en `CARTACOLIBRI_HOME`. Dentro: `index.sqlite` (el índice de búsqueda), `groups.json`, `library/uploads/` (los archivos que subes), `outputs/` (los resultados que elegiste guardar), `snapshots/` y `web.json` (páginas web guardadas), `highlights.json`, `watch.json`, `settings.json` y `clip.token` (un secreto para el bookmarklet: no lo compartas).
- **Tus originales son de solo lectura.** CartaColibri lee tus documentos y nunca los cambia, mueve ni elimina.
- **La página es solo local.** El servidor escucha únicamente en `127.0.0.1`, de modo que otros ordenadores de tu red no pueden alcanzarlo. También rechaza las peticiones cuya dirección u origen no sea local.
- **La cabecera `X-Colibri-UI`.** Cada llamada que la página hace a su propio servidor lleva esta cabecera. Una página web que visites en otra pestaña no puede añadirla, así que no puede hacer que tu navegador consulte la aplicación local a tus espaldas.
- **Nada sale de `127.0.0.1` salvo las páginas que pides descargar.** Sin telemetría, sin analítica, sin nube. web-grab solo descarga las direcciones que le das (y las páginas que elegiste vigilar). El sitio de presentación tampoco carga nada de otros servidores.
- **El historial está desactivado por defecto.** El historial del navegador web-grab solo existe si lo activas (`cartacolibri history on`), permanece en tu disco, y `cartacolibri history clear` lo borra.

## Estado sincero

CartaColibri es software **alpha** (versión 0.2.0-alpha): funciona, pero espera asperezas y conserva copias de seguridad de todo lo importante. Linux es la plataforma mejor probada: el navegador web-grab se autoprueba allí en la CI. En **Windows y macOS** el navegador se compila en la CI pero **nunca se ha ejecutado a mano**. Las comprobaciones automáticas en GitHub (CI) pasan en Linux, Windows y macOS. Tus documentos están a salvo en cualquier caso, porque solo se leen. Las descargas portátiles para Linux, Windows y macOS están en la página **Releases** de GitHub (marcadas como pre-release).

## Seguridad

¿Has encontrado una vulnerabilidad? Infórmala en privado, como se describe en [SECURITY.md](SECURITY.md); por favor, no abras primero una incidencia pública. Cómo se defiende el servidor (solo loopback, la cabecera `X-Colibri-UI`, sin direcciones privadas en web-grab, originales de solo lectura) está documentado en [docs/threat-model.md](docs/threat-model.md).

## Licencia y créditos

CartaColibri se publica bajo la **licencia MIT**. Es una implementación en Rust clean-room: habla con el motor [Colibrì](https://github.com/JustVugg/colibri) (JustVugg, Apache-2.0) solo a través de su pasarela HTTP pública y no contiene nada de su código. La capa de índice y búsqueda sigue el comportamiento descrito en el manual público de DocFetcher; no se usa ningún código de DocFetcher. El navegador web-grab está construido sobre la webview del propio sistema operativo y no contiene código de Falkon.

**Alexandru-Ionuț Chiuță** · **Alexandru Dumbrava** (coautor)

## Más

[Documentación completa](docs/cartacolibri.md) · [Motor Colibrì](https://github.com/JustVugg/colibri) · [Contribuir](CONTRIBUTING.md) · [📄 Tutorial ilustrado en PDF](docs/cartacolibri/CartaColibri-Tutorial.en.pdf)

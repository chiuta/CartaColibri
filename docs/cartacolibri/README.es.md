<p align="center"><img src="../../assets/cartacolibri-logo.png" width="320" alt="CartaColibri — Local AI Library"></p>

<p align="center"><b>Tus documentos, buscables y explicados — 100 % en local.</b></p>

<p align="center"><a href="README.en.md">English</a> · <a href="README.ro.md">Română</a> · <a href="README.fr.md">Français</a> · <a href="README.it.md">Italiano</a> · <b>Español</b> · <a href="README.pt.md">Português</a> · <a href="README.de.md">Deutsch</a> · <a href="README.hu.md">Magyar</a> · <a href="README.uk.md">Українська</a> · <a href="README.tr.md">Türkçe</a> · <a href="README.crh.md">Qırımtatarca</a> · <a href="README.ru.md">Русский</a> · <a href="README.sr.md">Српски</a> · <a href="README.sk.md">Slovenčina</a> · <a href="README.bg.md">Български</a> · <a href="README.hr.md">Hrvatski</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.yi.md">ייִדיש</a> · <a href="README.cs.md">Čeština</a> · <a href="README.pl.md">Polski</a> · <a href="README.hy.md">Հայերեն</a> · <a href="README.rue.md">Русиньскый</a> · <a href="README.sq.md">Shqip</a> · <a href="README.mk.md">Македонски</a> · <a href="README.rmy.md">Romani (Vlax)</a> · <a href="README.eo.md">Esperanto</a> · <a href="README.la.md">Latina</a></p>

CartaColibri es una biblioteca de IA local construida sobre el motor Colibrì. Indexa las carpetas que eliges, te deja buscar en ellas al instante y luego pide a un modelo de lenguaje local que resuma, extraiga datos o sintetice grupos de archivos, citando siempre el archivo de origen. Nada sale de tu ordenador y tus originales nunca se modifican.

## Tus primeros 5 minutos

No hace falta experiencia. Tres pasos y habrás buscado y resumido tus propios archivos.

1. **Arráncala.** Descomprime el zip portátil y ejecuta el lanzador, o escribe `cartacolibri start` en una terminal. Tu navegador muestra la página local, `http://127.0.0.1:8765/`.
2. **Añade una carpeta.** En la página abre **Biblioteca**, escribe la ruta de una carpeta como `~/Documents` y haz clic en **Añadir carpeta**. La primera indexación de una carpeta grande puede tardar unos minutos. Tus archivos solo se leen, nunca se modifican.
3. **Busca y luego pregunta.** Abre **RAG-fetch**, busca una palabra, marca unos cuantos archivos y crea un grupo. Después abre **RAG-CARTA**, elige **Resumir** y haz clic en **Ejecutar**. ¿Aún no tienes un modelo de IA? Marca **Modo sin conexión (sin modelo)** y pruébalo igualmente.

¿Prefieres la terminal? Los mismos tres pasos:

```bash
cartacolibri start                 # step 1 - leave this window open (use a second one for the rest)
cartacolibri add ~/Documents       # step 2
cartacolibri group set Demo ~/Documents
cartacolibri summarize "main points" --group Demo --mock   # step 3 - --mock = no AI model needed
```

## Qué hace

- **Biblioteca** — todos los documentos locales con su ubicación; añade o quita carpetas, sube archivos, míralos y, si quieres, guarda el texto OCR.
- **RAG-fetch** — índice de texto completo incremental al estilo DocFetcher (palabras, «frases», prefijo*, AND/OR/NOT, filtros por tipo, tamaño y ubicación) y **grupos** de archivos reutilizables.
- **RAG-CARTA** — tres tareas locales sobre un grupo: **resumir**, **extraer** (tabla o JSON, «NOT FOUND» en lugar de suposiciones) y **sintetizar** (temas, puntos comunes, contradicciones). Cada respuesta cita [S1], [S2]… y enumera sus fuentes.
- **Privada por diseño** — sin nube ni telemetría; los originales solo se leen. 27 idiomas: EN, RO, FR, IT, ES, PT, DE, HU, UK, TR, CRH, RU, SR, SK, BG, HR, EL, YI, CS, PL, HY, RUE, SQ, MK, RMY, EO, LA.
- **web-grab** — un pequeño navegador en Rust (clean-room) con pestañas, que conoce tu biblioteca: una insignia cuando la página ya está guardada (y cuando ha cambiado), documentos relacionados mientras navegas, guardado con un clic, preguntas a tu Colibrì local sobre una página — o sobre todas las pestañas abiertas, con citas. Un comando y un bookmarklet cubren otros navegadores. Además: 🖍 resaltados guardados con la página, 👁 páginas vigiladas con el detalle de los cambios (`cartacolibri webwatch`), instantánea HTML en cada guardado, historial con búsqueda opcional (`cartacolibri history on`), 🗂📝📊 resumen o extracción entre pestañas y `?pregunta` en la barra de direcciones para consultar toda tu biblioteca.

## Funciones avanzadas

- **Encuentra** — una barra de progreso durante la indexación; «¿Querías decir…?» para los errores de escritura, con sugerencias cuando nada coincide; los duplicados listados y un motivo claro para cada archivo omitido. Escribe filtros directamente en la casilla (`ext:pdf`, `path:`, `size:>1mb`, fechas `after:`/`before:`, expresiones regulares `re:`), marca **Búsqueda inteligente** para añadir palabras afines y mira cuántos hay de cada tipo de archivo.
- **Organiza** — etiquetas, una estrella y una nota privada en cada documento; sobreviven a la reindexación. Mira los documentos relacionados, lo que abriste hace poco y con más frecuencia, y guarda búsquedas como colecciones inteligentes.
- **14 tareas** — comparar, cronología, glosario, esquema, acciones, FAQ, tarjetas, cuestionario, traducir, explicar, contradicciones, además de resumir, extraer y sintetizar. Marca **verificar citas** para señalar las frases que las fuentes no respaldan y elige el idioma de la respuesta.
- **Chat** — haz preguntas encadenadas sobre toda tu biblioteca o sobre un grupo. Las respuestas citan sus fuentes o dicen con honestidad «no se encontró en tus documentos» en vez de adivinar. Cada respuesta muestra una puntuación de **Respaldo en las fuentes** y marca las frases o números que las fuentes no respaldan. Marca «Cada pregunta por separado» para no recordar nada, o limita los documentos a un periodo.
- **Comparte y protege** — exporta un grupo, una etiqueta o una búsqueda como Markdown, CSV, JSON o zip, con citas; una vista de Estadísticas con gráficos y cronología; una copia de seguridad en un solo archivo con sumas de verificación; Comprobar/Reparar para el índice.
- **Trae cosas** — importa los marcadores del navegador, una carpeta de Obsidian, Zotero/BibTeX, CSV de Pocket/Raindrop o exportaciones de Evernote, y sigue fuentes RSS/Atom (OPML de entrada y salida): se convierten en notas con búsqueda. También se indexan correos, calendarios, subtítulos y cuadernos.
- **Análisis** — “Contradicciones” (misma frase, otro número o fecha), “Mapa de temas” (burbujas), “Novedades” desde una fecha, “Comparar 2” documentos, “Nombres y números” (correos, enlaces, importes, fechas, teléfonos), “Dosier” sobre un nombre y “Verificar mi texto” frente a la biblioteca.
- **Automatiza y conecta** — `digest` repite una búsqueda guardada e informa solo de las novedades (se repite, añade a un archivo, resume o guarda un archivo de correo); `mcp` permite que otras apps de IA busquen, lean, pregunten, verifiquen y pidan dosieres en tu biblioteca, en solo lectura.
- **Copias y fechas** — “Duplicados” (documentos copia o casi copia, con su parecido) y “Cronología” (todas las frases con fecha en orden temporal).
- **Más análisis** — el examen de la biblioteca, qué falta, la escalera de respuestas, el turno de noche, los recibos, las preguntas permanentes, el abogado del diablo, la búsqueda en todos los idiomas, las correcciones de escritura a mano y el préstamo entre bibliotecas; además, el hilo de cada documento y «Mostrar en la página» para los pasajes citados de documentos escaneados.

## Novedades de 0.2.0-alpha.15

- **El examen de la biblioteca** — CartaColibri ahora se pone nota a sí mismo con tus documentos. `cartacolibri exam` (o «Más análisis» → «Examen de la biblioteca») hace preguntas a partir de frases de tus propios archivos, así que se sabe qué documento debe aparecer, y te dice con qué frecuencia lo encuentra cada modo de búsqueda, con una nota del 1 al 10 y consejos. Mide la búsqueda; no juzga si la redacción de un modelo es cierta.
- **Qué falta** — `gaps` enumera, sin ninguna IA, lo que tu biblioteca no tiene: documentos que se mencionan pero no están («Anexo 3», «nr. 412/2025»), huecos en los nombres de archivo numerados (inv-101, inv-102, inv-104 → falta el 103) y meses sin ningún documento en un flujo por lo demás constante.
- **La escalera de respuestas** — Ahora una pregunta sube solo hasta donde hace falta. `ladder` responde primero sin conexión, al instante, sin modelo; solo se consulta al modelo cuando esa respuesta no cubre la pregunta. Ves qué peldaño ha respondido y cuánto ha tardado cada uno.
- **El turno de noche** — `night run` hace una ficha de cada documento nuevo mientras no necesitas el ordenador: un resumen, las preguntas a las que responde, fechas, importes y contactos. De día, `night ask` (o «Turno de noche» en la página) responde al instante a partir de las fichas, y el modelo lento solo hace falta para lo que las fichas no cubren.
- **Recibos de las respuestas** — Cada respuesta puede guardarse como recibo: la pregunta, los pasajes citados y una suma de comprobación SHA-256 de cada archivo fuente. `receipt check` le dice a cualquiera que tenga los mismos archivos — sin IA y sin biblioteca — si los archivos siguen sin cambios y si cada pasaje está de verdad en su archivo. Un recibo muestra que una respuesta se corresponde con ciertos archivos; no es una firma y no demuestra quién la hizo.
- **Preguntas permanentes** — Guarda una pregunta, no una búsqueda. `standing run` la responde de nuevo cuando llegan documentos nuevos e informa solo de lo que ha cambiado en la respuesta: las frases que son nuevas, las que han desaparecido y los documentos que son nuevos entre sus fuentes.
- **El abogado del diablo** — Escribe una afirmación y `devil` enumera lo que en tu biblioteca la apoya y lo que habla en su contra — una frase sobre lo mismo con un número distinto o una negación — y cuántos documentos independientes tiene cada parte. No se usa ningún modelo. Es una lista de lugares que leer, no un veredicto.
- **Pregunta en un idioma, encuentra en todos** — `xsearch` traduce tu pregunta, con tu propio motor, a los idiomas en que están escritos tus documentos y busca cada versión; cada resultado dice qué idioma lo ha encontrado, y los pasajes se quedan en su original. Puedes escribir tú las traducciones (`--tr`), así que también funciona sin motor.
- **Citas al milímetro** — Para un pasaje citado de un documento escaneado o de una foto, «Mostrar en la página» dibuja rectángulos sobre la imagen justo donde está el pasaje; para un PDF con capa de texto indica la página. En la línea de comandos: `locate`. Las imágenes necesitan tesseract, los archivos PDF necesitan poppler.
- **Tu letra, aprendida de las correcciones** — Cuando una palabra escrita a mano se haya leído mal, regístrala con `hand correct WRONG RIGHT` (o «Correcciones de escritura a mano»). La grafía correcta se le da al modelo para las páginas siguientes de la misma persona, y la misma lectura errónea se enmienda después. Cada persona que escribe puede tener su propio perfil. No se entrena nada y nada sale del ordenador.
- **El hilo de un documento** — `trail PATH` (o «Hilo del documento» en el visor) muestra cómo entró un documento y qué le ha pasado desde entonces: subido, guardado desde la web, llegó desde LegatorOCR, indexado, renombrado, citado en una respuesta. Los pasos que solo se deducen del lugar o del nombre del archivo se marcan como suposiciones.
- **Préstamo entre bibliotecas** — Con `lend serve`, otro CartaColibri de tu red puede hacer una pregunta a tu biblioteca usando `borrow`. Tu biblioteca busca los pasajes y estos te esperan; solo se entregan los que tú apruebas — un nombre de archivo y el texto, nunca un archivo ni la ruta de una carpeta. Está apagado hasta que lo inicias, necesita tu token y usa HTTP sin cifrar: úsalo en una red en la que confíes.

## Novedades de 0.2.0-alpha.3 a alpha.14

- **Filtros directamente en la casilla de búsqueda** — Escribe `ext:pdf`, `path:contratos`, `size:>1mb`, `after:2025-01`, `before:2025-06-30` o `re:FAC-\d+` (expresión regular) junto a tus palabras y los resultados se acotan. Funcionan en la página web, en la línea de comandos y a través de la API.
- **Búsqueda inteligente** — Marca «Búsqueda inteligente» y tu IA local añade algunos sinónimos y palabras afines (como un simple OR: las coincidencias exactas siguen primero). Las palabras añadidas se muestran bajo la casilla. Sin motor en marcha obtienes la búsqueda normal.
- **Chat de pregunta única** — Marca «Cada pregunta por separado» y el chat olvida las preguntas anteriores: cada respuesta sale solo de tus documentos, con sus fuentes.
- **Un servidor MCP para otras apps de IA** — `cartacolibri mcp` permite que otras aplicaciones de IA busquen en tu biblioteca, lean un documento y le hagan preguntas mediante el Model Context Protocol. Es de solo lectura, se ejecuta en tu ordenador y solo llega a los documentos que devolvió la búsqueda.
- **Un resumen de las novedades** — `cartacolibri digest NOMBRE` repite una búsqueda guardada e informa solo de los documentos que aparecieron desde la última vez. Añade `--every 60` para repetir cada hora, `--out informe.md` para añadir a un archivo y `--summarize` para un resumen corto de tu IA local.
- **Saber cuánto fiarte de una respuesta** — Cada respuesta del chat muestra ahora una puntuación «Respaldo en las fuentes»: cuánto de cada frase se encuentra de verdad en las fuentes citadas, con las frases por revisar y los números que no aparecen en ninguna fuente.
- **Compara dos documentos y mira todos los nombres y números** — Marca dos documentos y pulsa «Comparar 2» para ver, frase a frase, qué difiere entre dos versiones. «Nombres y números» lista todos los correos, enlaces, importes, fechas y teléfonos de tu biblioteca y dónde aparecen. En la línea de comandos: `compare` y `entities`.
- **Detecta contradicciones, mira el mapa de temas, sigue lo que cambió** — «Contradicciones» lista frases de documentos distintos iguales salvo un número o una fecha (500 frente a 550). «Mapa de temas» agrupa tus documentos por tema. «Novedades» lista lo que cambió desde una fecha. En la línea de comandos: `conflicts`, `topics`, `changes --since`.
- **Verifica tu propio texto frente a tu biblioteca** — Pega un borrador en «Verificar mi texto» y cada frase se marca como respaldada, en parte, números distintos o no encontrada, con la mejor prueba de tus documentos. «Dosier» reúne todo lo que tu biblioteca dice de un nombre o término, con sus fechas e importes. Otras apps de IA acceden a ambos por el servidor MCP.
- **Pregunta sobre un periodo y recibe los resúmenes como archivo de correo** — En el chat elige «Documentos desde … hasta …» y la respuesta sale solo de documentos modificados en ese periodo (línea de comandos: `chat --since --until`). El mapa de temas es ahora una imagen de burbujas en las que puedes pulsar. `digest --mail-to tu@example.org` guarda además cada informe como archivo de correo en la carpeta outbox; añade `--sendmail` para entregarlo al programa de correo de tu ordenador. Nada más sale de tu ordenador.
- **Conecta los servicios de chat que conoces y compáralos** — `cartacolibri providers` lista Ollama, LM Studio, openset-llm, Locally Uncensored, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude y Meta; `--provider NOMBRE:MODELO` usa uno en el chat y las tareas, y `versus` hace la misma pregunta a varios sobre los mismos pasajes. Los servicios en la nube piden `--allow-cloud` y una clave, porque se les envían tus pasajes.
- **Historial del chat y botón al navegador web-grab** — Bajo el chat hay ahora una lista de tus conversaciones: búscalas, abre una para leerla y seguir donde lo dejaste, borra una o todas. Solo se guardan en tu navegador. En «Traer cosas de otro sitio» un botón nuevo abre el navegador web-grab sobre la misma biblioteca. También puedes guardar todo el historial en un archivo e importarlo de nuevo; es el mismo formato abierto que usa Colibri Companion ([docs/CHAT-HISTORY.es.md](../CHAT-HISTORY.es.md)).
- **OCR con LegatorOCR, «Borrar la selección», motivos de omisión legibles** — Los escaneos y las fotos ya se pueden leer con LegatorOCR, el mismo programa que usa Colibri Companion (tesseract sigue funcionando). Un botón nuevo «Borrar la selección», `cartacolibri forget` y una ✕ junto a los archivos omitidos los quitan para siempre de la biblioteca, sin tocar los archivos. Los motivos de omisión salen ahora en tu idioma y el límite de 80 MB se sube con CARTACOLIBRI_MAX_FILE_MB.
- **Encuentra copias y lee tu biblioteca como una cronología** — «Duplicados» lista los documentos que son copias o casi copias, con su parecido. «Cronología» ordena en el tiempo todas las frases con fecha de tu biblioteca, con su documento. En la línea de comandos: `dupes`, `chronology`.
- **Búsqueda por significado, medir la búsqueda, más formatos** — `embed` prepara la búsqueda por significado con el modelo de embeddings de tu motor local; luego `search --mode hybrid` encuentra textos que usan otras palabras que tu pregunta, y `eval` mide qué tan bien cada modo encuentra lo que esperas. Formatos nuevos: tar y tar.gz, hojas y presentaciones OpenDocument, archivos de Office con macros y los antiguos doc, xls y ppt mediante antiword, catdoc o LibreOffice. Las herramientas sobre toda la biblioteca (nombres y números, copias, conflictos, temas) pasaron de minutos a menos de un segundo con 20.000 documentos, y los filtros ahora ven toda la biblioteca.
- **Botones que dicen la verdad y sin corte a los 10 minutos** — «Abrir el navegador web-grab» ahora comprueba que el navegador se abrió de verdad y, si no, muestra el motivo que dio. Un botón nuevo, «Abrir LegatorOCR», junto a las opciones de OCR, abre la ventana de LegatorOCR. Una tarea o un chat largo (un modelo grande sobre un grupo grande puede tardar muchos minutos) ya no lo corta la página a los 10 minutos con «The operation was aborted»: solo cuenta el límite del motor, y un cronómetro muestra cuánto lleva en marcha.
- **LegatorOCR se encuentra mejor y los escaneos anchos se leen enteros** — CartaColibri ahora busca LegatorOCR a su lado, en una carpeta `App` y en las carpetas de un archivo descomprimido, y nota una copia añadida sin reiniciar. Los escaneos JPG anchos ya no se cortan en dos, así que no se pierden líneas, y los PDF escaneados pasan por OCR aunque poppler esté instalado. «Abrir LegatorOCR» crea además una carpeta `from-legatorocr` que forma parte de tu biblioteca: guarda allí un PDF o un texto y entra en la biblioteca en la siguiente indexación.
- **Guarda desde LegatorOCR directamente en tu biblioteca** — Cuando LegatorOCR se abre desde CartaColibri, su menú Archivo ofrece ahora «Guardar el PDF en la biblioteca de CartaColibri». El PDF va a la carpeta `from-legatorocr` de la biblioteca sin cuadro de diálogo (un nombre existente recibe -2, -3, … para que nada se sustituya) y se indexa con el resto. Hace falta una versión de LegatorOCR que incluya el nuevo elemento de menú; las más antiguas siguen funcionando, solo guardas a mano en esa carpeta.
- **Ordena la biblioteca y los resultados por cualquier columna** — Haz clic en el título de una columna de la lista de la biblioteca o de los resultados para ordenar: nombre de la A a la Z, tipo, tamaño (primero los mayores) o ubicación. Un segundo clic invierte el orden, un tercero restablece el orden original (en los resultados: por relevancia). La flecha del título muestra la dirección, los títulos funcionan con el teclado (Tab, luego Intro o Espacio) y los lectores de pantalla anuncian el orden.
- **Lo que guarda LegatorOCR entra solo en la biblioteca, y los documentos se pueden renombrar** — Los archivos que LegatorOCR guarda en la carpeta `from-legatorocr` de la biblioteca se recogen ahora automáticamente: unos segundos después de que el archivo esté completo, se indexa y aparece en la lista, y un mensaje dice cuántos han llegado. Ya no hace falta pulsar «Actualizar el índice». Un botón nuevo, Renombrar, junto a «Eliminar seleccionados», renombra el propio archivo en su carpeta (la extensión se conserva, un nombre ya usado se rechaza); la entrada de la biblioteca y los grupos que lo incluyen lo siguen, así que nada se indexa de nuevo.
- **Lee cartas manuscritas y conserva solo los hechos** — Activa «Leer la letra manuscrita» (en el panel lateral, o `--handwriting`, o `CARTACOLIBRI_HANDWRITING=1`) y las fotos o escaneos de cartas manuscritas van a tu propio motor de IA, que mira la imagen y escribe el texto; ese texto se indexa y se busca como cualquier documento. Si el modelo no ve imágenes, se usa el OCR normal. Una tarea nueva, Cartas: solo los hechos (`cartacolibri task letters`), escribe después un resumen que conserva solo lo que ocurrió — quién, qué, cuándo, dónde — y deja fuera saludos, sentimientos y opiniones; una palabra que el modelo no pudo leer queda [illegible] y nunca se adivina. El modelo es el primero que lista tu motor, o `COLI_VISION_MODEL`. Para leer lo mejor posible, la imagen se endereza primero y se igualan sus sombras, las páginas altas se cortan en tiras que se solapan, cada página se lee dos veces (mejorada y simple) y las dos lecturas se comparan palabra por palabra; las palabras dudosas se marcan [?palabra], y los nombres, números y fechas nunca se adivinan. El mejor modelo con visión que lista tu motor se elige solo, una lista de nombres y lugares en `handwriting-words.txt` (uno por línea, en la carpeta de datos de CartaColibri) le ayuda a escribirlos bien, `COLI_HANDWRITING_LANG` le dice el idioma, y cada lectura se guarda, así que una página nunca se lee dos veces. También sirven las imágenes TIFF y BMP, y `COLI_HANDWRITING_QUALITY=fast` cambia esmero por velocidad. Las imágenes van solo a un motor de este ordenador o de tu red local (en otro sitio hace falta `COLI_ALLOW_CLOUD=1`), una página en blanco nunca se envía al modelo, y una página que falla a medias continúa donde se quedó.
- **Escritura a mano: las páginas torcidas, del revés o rayadas se leen mejor** — Una página fotografiada de lado se endereza primero, se quitan las rayas del cuaderno y se recortan la mesa y los márgenes vacíos, de modo que la escritura llene la imagen. Si la primera franja no parece lenguaje, se prueba la página girada un cuarto, media vuelta y tres cuartos, y se queda con la mejor posición: una foto tomada de lado o un escaneo puesto del revés ya no vuelve como un sinsentido. Las páginas altas se cortan entre las líneas de texto, nunca por medio de una, y las lecturas de cada franja se comparan por separado, así que una página larga se revisa línea a línea. Los nombres de `handwriting-words.txt` se devuelven a tu ortografía cuando la lectura los escribió sin diacríticos o con una letra distinta, la ș y la ț rumanas salen siempre con coma (nunca con cedilla), se quitan la charla del modelo, las repeticiones sin fin y los caracteres invisibles, y la instrucción conoce ahora la escritura y la ortografía antigua del idioma (Kurrent para el alemán, rumano antiguo). Para la lectura más cuidadosa pon `COLI_HANDWRITING_QUALITY=max`: una tercera lectura de alto contraste, cada una de las tres pedida de otra manera (letra por letra, primero cifras y fechas), y una votación.
- **Botones laterales para LegatorOCR, el historial del chat y la copia de la biblioteca; más rápido con bibliotecas grandes** — Tres botones nuevos en la barra lateral: «Abrir LegatorOCR» (movido allí desde el panel de la biblioteca), «Historial del chat» (abre el chat en tus conversaciones anteriores) y «Copia de la biblioteca». La ventana de la copia descarga una copia y ahora también puede restaurar una: elige el zip, se comprueba al momento y se restaura la próxima vez que se inicie CartaColibri; hasta entonces puedes cancelar. Una biblioteca con miles de documentos se abre más rápido: la lista construye las primeras 300 filas y añade más a medida que te desplazas, y las dos imágenes de la página son mucho más pequeñas.

## Novedades de la 0.2.0-alpha.2

- **La dirección del motor funciona sola** — `http://127.0.0.1:8000` y `http://127.0.0.1:8000/v1` valen las dos. CartaColibri lee la lista de modelos en `/v1/models`, elige solo el modelo cargado y ya no necesita una página `/health`. Esto arregla el mensaje «AI engine not running (404)».
- **Encuentra tu IA solo** — CartaColibri busca un motor en marcha en este ordenador: los ajustes propios de Colibri Companion, un archivo de descubrimiento y después los puertos locales habituales (8000, 8080, 11434, 1234, 8001, 5000). Solo se sondean direcciones loopback. Abre ⚙ para ver lo que encontró o pulsa «Iniciar Colibri Companion».
- **Estado y velocidad en directo** — La cabecera muestra el modelo en marcha y si se encontró automáticamente, actualizado cada pocos segundos. Bajo cada respuesta ves los tokens usados y la velocidad; por debajo de 3 tokens/s recibes el consejo de elegir un modelo más pequeño. Las peticiones llegan al motor de una en una.
- **Páginas web desde el diálogo de importación** — En «Traer cosas de otro sitio» los canales de noticias dieron paso a web-grab: pega una dirección y guarda la página como un único archivo HTML o MHTML en tu biblioteca. Los canales siguen ahí, plegados.
- **Tres botones en el navegador web-grab** — «Save to folder» guarda la copia de texto en tu biblioteca, «Grab website HTML» guarda la página (Mayús+clic para MHTML), «PDF» la imprime en PDF. El PDF es silencioso en Linux; en Windows y macOS se abre el diálogo de impresión y eliges «Guardar como PDF».
- **Las páginas guardadas se pueden buscar** — Los archivos `.mhtml` y `.html` se indexan con el juego de caracteres correcto, así que una página guardada se encuentra como cualquier documento. Las partes de una página que viven en direcciones privadas nunca se descargan ni se enlazan.

## Inicio rápido

Compílala (o descarga el zip portátil) y arranca la página local. Para las tareas de IA, arranca también el motor Colibrì con un modelo que quepa en tu RAM (mira su documentación):

```bash
git clone https://github.com/chiuta/CartaColibri
cd CartaColibri
cargo build --release                       # Rust 1.90+, or use the portable zip
./target/release/cartacolibri serve         # then open http://127.0.0.1:8765/
coli web --model ~/colibri-models/<model>   # Colibrì engine, only for the AI tasks
```

O usa la línea de comandos, sin modelo para probar (`--mock` es un modo sin conexión):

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
| `start [--folder F] [--port N] [--no-open] [--no-serve]` | Inicio guiado: eliges una carpeta, se indexa y se abre la página web. |
| `doctor` | Comprueba el motor, el OCR, las herramientas PDF, el disco y el puerto, e indica la solución exacta de cada problema. |
| `add FOLDER`, `remove FOLDER`, `folders`, `index [FOLDER]`, `problems` | Añade u olvida una carpeta (los archivos nunca se tocan), lista las carpetas, reindexa y lista los archivos que no se pudieron leer. |
| `watch [--interval S]` | Mantiene el índice al día: reescanea las carpetas cada S segundos. |
| `search QUERY [--ext pdf,txt] [--min-kb N] [--max-kb N] [--path P] [--group G] [--mode bm25\|semantic\|hybrid] [--json]` | Busca en la biblioteca. Palabras, «frases», prefijo*, AND/OR/NOT y filtros en la propia consulta: `ext:pdf` `path:contratos` `size:>1mb` `after:2025-01` `before:2025-06-30` `re:FAC-\d+`. |
| `list [--group G] [--json]`, `group set/list/show/rm/from-search` | Lista los documentos; los grupos son conjuntos de documentos con nombre donde buscar o sobre los que preguntar. |
| `summarize`, `extract`, `synthesize` (same options as `task`, with `--fields`) | Atajos para las tres tareas principales: resumir cada documento, extraer campos o combinar varios en una respuesta. |
| `grab URL`, `bookmarklet` | Guarda una página web en la biblioteca (HTML, MHTML o PDF); el bookmarklet lo hace desde cualquier navegador. |
| `serve [--port N] [--url ENGINE]` | Inicia la página web en este ordenador (http://127.0.0.1:PORT). |
| `completions bash\|zsh\|fish\|powershell`, `import-json FILE` | Imprime un script de autocompletado con Tab para tu shell; reimporta etiquetas, estrellas, notas y grupos exportados como JSON. |
| `task NAME [request] --group G \| --tag T \| --query Q [--mock] [--verify] [--lang xx] [--save md\|html\|txt]` | las 14 tareas (compare, timeline, glossary, outline, actions, faq, flashcards, quiz, translate, explain, contradictions, summarize, extract, synthesize); `--verify` marca las frases cuyo `[S#]` el texto no respalda |
| `chat [--group G] [--since DATE] [--until DATE] [--lang xx] [--fallback]` | preguntas encadenadas sobre tu biblioteca; respuestas citadas o «no se encontró en tus documentos» |
| `tag add/rm/list/show`, `star [--off]`, `note` | tu organización personal, que se conserva tras reindexar |
| `saved add/list/run/rm` | búsquedas guardadas / colecciones inteligentes |
| `recent`, `related PATH` | lo que abriste hace poco; documentos parecidos |
| `export [--saved NAME] --format md\|csv\|json\|zip` | comparte un grupo, una etiqueta o una búsqueda guardada, con citas |
| `backup OUT [--index]`, `backup-check ZIP`, `restore ZIP` | copia de seguridad en un solo archivo con sumas de verificación; compruébala; restáurala |
| `verify [--repair]` | comprueba el índice; con `--repair` lo reconstruye a partir de tus archivos |
| `stats`, `timeline` | cifras de tu biblioteca; documentos por mes |
| `import PATH` | marcadores `.html`, carpeta de Obsidian, `.bib`, Pocket/Raindrop `.csv`, Evernote `.enex` |
| `feeds add/list/rm/poll`, `feeds opml-import/opml-export` | suscripciones RSS/Atom guardadas como notas |
| `webwatch`, `history` | páginas web vigiladas con diferencias; historial de navegación opcional |
| `forget PATH… \| --list \| --undo PATH…` | Quita archivos de la biblioteca para siempre (como «Borrar la selección» en la página web): los archivos en sí no se tocan y reindexar no los devuelve. `--list` los muestra, `--undo` los readmite. |
| `providers [--json]` | Lista los servicios de chat a los que puedes conectarte (Ollama, LM Studio, openset-llm, Locally Uncensored, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude, Meta) y cuáles están listos. Usa uno con `--provider NOMBRE[:MODELO]` en `chat`, `task`, `summarize`…; los de la nube piden además `--allow-cloud` y una clave, porque se les envían tus pasajes. |
| `versus "QUESTION" [--providers mock,colibri,ollama:llama3.2,mistral:MODEL…] [--group G] [--lang xx] [--allow-cloud] [--json]` | Hace la misma pregunta a varios modelos sobre los mismos pasajes y los compara: tiempo, longitud, citas y cuántas parecen sin respaldo, y luego cada respuesta. |
| `digest NAME [--every MIN] [--out FILE.md] [--summarize] [--all] [--mail-to ADDR [--sendmail]]` | Repite una búsqueda guardada e informa solo de los documentos nuevos desde la última vez; puede repetirse, añadir a un archivo, resumir con tu IA local o guardar un archivo de correo en la carpeta outbox. |
| `entities [--kind email\|url\|money\|date\|phone] [--group G] [--json]` | Todos los correos, enlaces, importes, fechas y teléfonos de tus documentos, con los documentos donde aparecen. |
| `compare A B [--json]` | Compara dos documentos frase a frase: cuánto se parecen y qué hay solo en uno (A y B son rutas o su final). |
| `conflicts [--group G] [--json]` | Pares de frases de documentos distintos iguales salvo un número o una fecha (500 frente a 550): candidatos para revisar, no veredictos. |
| `dupes [--group G] [--min 0.6] [--json]` | Encuentra documentos que son copias o casi copias entre sí (exportaciones, borradores, el mismo archivo guardado dos veces), con su parecido y cuánto del más pequeño está dentro del otro. |
| `chronology [--group G] [--limit N] [--json]` | Todas las frases con fecha de la biblioteca en orden temporal, con su documento (fechas como 2025-03-12, 12.03.2025 o 12/03/2025, primero el día; o con el nombre del mes en cualquiera de los 8 idiomas: 12 de marzo de 2025, 12 March 2025). El recuento mensual de documentos es `timeline`. |
| `embed [--embed-model M] [--batch 32] [--limit N] [--reset] [--mock] [--json]` | Prepara la búsqueda por significado: el modelo de embeddings de tu motor local convierte cada pasaje en un vector guardado en el índice de la biblioteca. Incremental (solo pasajes nuevos o cambiados), reanudable (`--limit`), y nada sale de tu equipo. Luego `search --mode semantic` o `--mode hybrid` (palabras y significado juntos) encuentra textos que usan otras palabras que tu pregunta. |
| `eval FILE [--modes bm25,semantic,hybrid] [--json]` | Mide qué tan bien la búsqueda encuentra lo que esperas. FILE tiene una pregunta por línea con los archivos esperados (`pregunta<TAB>archivo1,archivo2`) o es JSON (`[{"q": "...", "expect": ["lease.txt"]}]`). Muestra hit@1, hit@5, hit@10 y MRR por modo, y las preguntas no encontradas. |
| `topics [--json]` | Agrupa los documentos por tema (sus palabras más características). |
| `dossier TERM [--json]` | Todo lo que la biblioteca dice de un nombre o término: pasajes por documento, más las fechas e importes hallados. |
| `changes --since DATE [--json]` | Documentos modificados desde una fecha (YYYY, YYYY-MM o YYYY-MM-DD), los más recientes primero. |
| `factcheck FILE\|- [--json]` | Verifica un texto tuyo frente a la biblioteca: cada frase se marca como respaldada, en parte, números distintos o no encontrada, con la mejor prueba. |
| `mcp [--url ENGINE] [--mock]` | Servidor MCP por stdio para que otras apps de IA busquen, lean, pregunten, verifiquen y pidan dosieres en tu biblioteca (solo lectura). |
| `exam [--n 40] [--group G] [--modes bm25,semantic,hybrid] [--answers N] [--json]` | El examen propio de la biblioteca: preguntas hechas a partir de frases de tus documentos ponen nota a cada modo de búsqueda, con una nota del 1 al 10 y consejos. `--answers N` además hace N preguntas al chat e informa de lo bien fundamentadas que están las respuestas. |
| `gaps [--group G] [--json]` | Qué falta, sin IA: documentos mencionados pero ausentes, huecos en los nombres de archivo numerados, meses sin ningún documento. |
| `ladder "QUESTION" [--small NAME:MODEL]… [--min 60] [--group G] [--lang xx] [--receipt FILE] [--json]` | Respuestas que suben solo hasta donde hace falta: primero sin conexión y sin modelo, luego los modelos `--small`, luego el principal; dice qué peldaño ha respondido. |
| `night status`, `night run [--max N] [--minutes M] [--quick]`, `night show PATH`, `night ask "QUESTION"` | El turno de noche: una ficha de cada documento nuevo (resumen, las preguntas a las que responde, fechas, importes, contactos); `night ask` responde al instante a partir de las fichas, sin modelo. |
| `receipt make "QUESTION" [--out FILE]`, `receipt check FILE [--root DIR] [--json]` | Un recibo contiene la pregunta, los pasajes citados y una suma de comprobación SHA-256 de cada archivo fuente; `receipt check` lo verifica sin IA y sin biblioteca. No es una firma. |
| `standing add NAME "QUESTION"`, `standing list`, `standing rm NAME`, `standing run [NAME] [--every MIN] [--json]` | Preguntas permanentes: `run` las responde de nuevo e informa solo de lo que ha cambiado en la respuesta. |
| `devil "STATEMENT" [--group G] [--json]` | El abogado del diablo: lo que apoya una afirmación y lo que habla en su contra (otro número, una negación), con los documentos independientes de cada parte. Sin modelo; no es un veredicto. |
| `xsearch "QUESTION" [--langs hu,de] [--tr "hu: …; de: …"] [--gloss] [--group G] [--json]` | Pregunta en un idioma, encuentra en todos: la pregunta se busca en cada idioma de tus documentos, traducida por tu motor o por ti (`--tr`); `--gloss` traduce los pasajes encontrados. |
| `locate PATH "PASSAGE" [--json]` | En qué lugar de la página está un pasaje: la página y un rectángulo por línea. Las imágenes necesitan tesseract, los archivos PDF con capa de texto necesitan poppler. |
| `hand correct WRONG RIGHT [--hand NAME]`, `hand assign PATH NAME`, `hand forget WRONG`, `hand list`, `hand reread PATH` | Perfiles de escritura a mano: una palabra corregida se usa en las páginas siguientes de la misma persona; `reread` hace que un documento se lea de nuevo en el siguiente `index`. |
| `trail PATH [--json]` | El hilo de un documento: cómo entró y qué le ha pasado desde entonces; los pasos deducidos se marcan como suposiciones. |
| `lend serve [--port 8766] [--bind 127.0.0.1]`, `lend token`, `lend pending`, `lend approve ID [--only 1,3]`, `lend deny ID` | Permite que otro CartaColibri de tu red pregunte a tu biblioteca; solo se entregan los pasajes que tú apruebas, nunca un archivo ni la ruta de una carpeta. HTTP sin cifrar: úsalo en una red en la que confíes. |
| `borrow URL "QUESTION" --token TOKEN [--wait 120] [--json]` | Hace una pregunta a otra biblioteca CartaColibri y espera los pasajes que apruebe su propietario. |

## Cómo encaja todo

Capa 0 — tus carpetas (solo lectura) → RAG-fetch — índice, búsqueda, grupos → RAG-CARTA — tareas de IA con el motor Colibrì.

## Preguntas frecuentes

**¿Qué significa «local»?**  
Todo se ejecuta en tu propio ordenador: la página, el índice de búsqueda y el modelo de IA. Funciona incluso sin red. Las únicas excepciones son web-grab, que descarga las páginas web que le pides, y la comprobación opcional de una versión nueva (`cartacolibri doctor --check-update`), que solo se ejecuta si la pides.

**¿Se envían mis datos a algún sitio?**  
No. No hay nube, ni cuenta, ni telemetría, ni analítica de uso. El único tráfico que sale de tu equipo es el que pides explícitamente, por ejemplo las páginas web que descarga web-grab o, con `cartacolibri doctor --check-update`, una petición a api.github.com (que ve tu dirección IP) para buscar una versión nueva. Detalles en «Privacidad y seguridad».

**Colibrì no está en marcha. ¿Puedo usarla igualmente?**  
Sí. La Biblioteca y la búsqueda nunca necesitan un modelo. Para resumir, extraer y sintetizar marca **Modo sin conexión (sin modelo)** (`--mock` en la línea de comandos): obtienes una respuesta sencilla construida con tus archivos, con citas, pero sin redacción real de IA. Para respuestas de verdad, arranca el motor Colibrì.

**¿Qué es Colibrì y lo necesito?**  
[Colibrì](https://github.com/JustVugg/colibri) es un motor local aparte que ejecuta el modelo de lenguaje. Solo lo necesitas para las respuestas de IA. Elige un modelo cuyo archivo sea menor que tu RAM libre y empieza por uno pequeño. Mira la documentación de Colibrì.

**¿Qué archivos puede leer?**  
Texto y notas (txt, md, rst, log, csv, json, yaml, html, rtf), PDF, archivos de Word, OpenDocument, PowerPoint y Excel (docx, odt, pptx, xlsx), epub y, con el OCR activado, imágenes y PDF escaneados. También correo (eml, mbox), calendarios y contactos (ics, vcf), archivos zip, tar y tar.gz, hojas y presentaciones OpenDocument (ods, odp) y los antiguos doc, xls y ppt si tienes instalado antiword, catdoc o LibreOffice.

**¿Y los escaneos y fotos de documentos?**  
Activa el OCR (`--ocr` o `CARTACOLIBRI_OCR=1`). Necesita `tesseract` instalado en tu ordenador, y `pdftoppm` para los PDF escaneados. La página te avisa cuando falta tesseract.

**¿Cómo actualizo?**  
Versión portátil: descarga el zip más reciente y descomprímelo. Desde el código fuente: `git pull` y luego `cargo build --release`. Tus datos en `~/.cartacolibri` se quedan donde están y el índice se refresca solo, únicamente en lo que cambió.

**¿Cómo lo borro todo?**  
Borra la carpeta del programa y después la carpeta de estado `~/.cartacolibri` (o la que indique `CARTACOLIBRI_HOME`). Eso es todo: tus documentos nunca se tocaron.

**¿Algo especial en Windows o macOS?**  
El zip portátil existe para ambos, pero Linux es el sistema mejor probado. El navegador web-grab se compila en CI para Windows y macOS y allí nunca se ha ejecutado a mano. En Windows necesita el runtime de WebView2. Si tu sistema te pide confirmar la apertura de un programa descargado, confirma solo si lo obtuviste de la página del proyecto.

**¿Es estable?**  
La 0.2.0 es la primera versión estable: el núcleo funciona y está probado, y las comprobaciones automáticas de GitHub pasan en Linux, Windows y macOS. El navegador web-grab sigue sin haberse ejecutado a mano en Windows ni en macOS. Espera algunas asperezas y cuéntanoslas.

**¿Puede buscar por significado, no solo por palabras?**  
Sí, de forma opcional. Ejecuta una vez `cartacolibri embed`: el modelo de embeddings de tu motor local convierte cada pasaje en números, guardados en tu propio archivo de índice (después solo se rehacen los pasajes nuevos o cambiados). Luego `search --mode hybrid` (o `semantic`) encuentra un texto aunque use otras palabras que tu pregunta. Necesita un modelo de embeddings en el motor (con Ollama: `ollama pull nomic-embed-text`). Sin él, la búsqueda por palabras funciona igual que antes. `cartacolibri eval` mide qué tan bien cada modo encuentra lo que esperas.

**¿Qué no puede hacer?**  
No tiene agentes que actúen solos, búsqueda web, cuentas de usuario, app para el móvil ni sincronización entre ordenadores. La búsqueda por palabras es exacta, pero las herramientas de análisis (conflictos, duplicados, cronología, nombres y números) usan reglas sobre palabras y números, no comprensión: señalan cosas que revisar, no son veredictos. Las respuestas valen lo que valga el modelo que ejecutes en local. Las 8 traducciones no las han revisado hablantes nativos y el proyecto es joven. El correo .msg y .pst no se lee (expórtalo a .eml o .mbox), y el audio y el vídeo no se transcriben.

**¿Cómo sobreviven las etiquetas, estrellas y notas a la reindexación?**  
No se guardan en el índice de búsqueda, sino en un pequeño archivo aparte, `organize.json`, en tu carpeta `<home>`, ligado a la ruta de cada documento. Así que **Actualizar índice**, una reindexación completa e incluso **Comprobar/Reparar** (que reconstruye el índice) no las tocan. Si renombras o mueves un archivo, cuenta como un documento nuevo y las etiquetas se quedan con la ruta antigua.

**¿Cómo hago una copia de seguridad y la restauro?**  
Abre **Estadísticas** y pulsa **Descargar copia de seguridad** (marca la casilla para incluir el índice), o ejecuta `cartacolibri backup my.zip`. Es un único zip con sumas de verificación que contiene tus etiquetas, notas, grupos, búsquedas guardadas y notas importadas, nunca tus documentos originales. `cartacolibri backup-check my.zip` la comprueba y `cartacolibri restore my.zip` lo devuelve todo a su sitio. Guarda el zip en otro sitio que no sea este ordenador.

**¿Cómo importo marcadores, Obsidian o Zotero?**  
Haz clic en **Traer cosas** en la Biblioteca, o ejecuta `cartacolibri import RUTA`. Entiende una exportación de marcadores del navegador (`.html`), una carpeta de Obsidian, un archivo Zotero/BibTeX `.bib`, archivos `.csv` de Pocket o Raindrop y exportaciones de Evernote `.enex`. Cada elemento se convierte en una pequeña nota de tu biblioteca que puedes buscar, etiquetar y citar. Tus originales solo se leen.

**¿Cómo funcionan las fuentes (feeds)?**  
En **Traer cosas → Fuentes**, pega una dirección RSS o Atom y pulsa **Añadir**. Cuando pulsas **Comprobar ahora** (o ejecutas `cartacolibri feeds poll`), las novedades se guardan como notas y se indexan, así que puedes buscarlas y preguntar sobre ellas. Nada se ejecuta solo en segundo plano. Puedes traer y llevar tus suscripciones como OPML.

**¿Qué hace «verificar citas»?**  
Cuando la IA responde, CartaColibri relee cada frase. Si una frase no tiene cita `[S#]`, o la fuente citada no contiene en realidad lo que dice la frase, se marca como `[unsupported]`. Es una red de seguridad rápida, no una garantía: abre la fuente para todo lo importante.

**¿Por qué se rechazó una página web?**  
web-grab solo descarga páginas públicas. Las direcciones de tu propia máquina o de una red privada (`localhost`, `192.168.x.x`, `10.x.x.x` y similares) se rechazan, para que ninguna página web pueda engañarlo y hacerle leer tus servicios internos. Si de verdad lo quieres, por ejemplo para tu propia intranet, arranca CartaColibri con `CARTACOLIBRI_GRAB_LOCAL=1`.

## Cuando algo falla

Prueba primero `cartacolibri doctor`: revisa tu instalación y te dice qué arreglar.

| Síntoma | Causa probable | Qué hacer |
|---|---|---|
| `cartacolibri: command not found` | La carpeta del programa no está en tu PATH. | Ejecútalo con su ruta completa, por ejemplo `./target/release/cartacolibri`, o usa el lanzador del zip portátil. |
| La página no se abre en `http://127.0.0.1:8765/` | La página local no está en marcha, o el puerto está ocupado. | Ejecuta `cartacolibri start`. Si el puerto está ocupado, ejecuta `cartacolibri serve --port 8766` y abre esa dirección. |
| No sabes qué falla | Falta algo en la configuración. | Ejecuta `cartacolibri doctor`: revisa la configuración y te dice qué arreglar. |
| Las tareas de IA dicen que no alcanzan Colibrì | El motor Colibrì no está en marcha, o escucha en otra dirección (por defecto `http://127.0.0.1:8000`). | Arráncalo (`coli web --model ~/colibri-models/<model>`) o pásale su dirección con `--url`. Mientras tanto, marca **Modo sin conexión (sin modelo)**. |
| Los archivos nuevos no aparecen en la búsqueda | El índice aún no los ha visto. | Haz clic en **Actualizar índice** o ejecuta `cartacolibri index`. `cartacolibri watch` lo mantiene al día automáticamente. |
| Algunos archivos aparecen en «Archivos omitidos» | Están dañados, protegidos, no admitidos o son escaneos. | Ejecuta `cartacolibri problems` para ver el motivo. Para escaneos, activa el OCR. |
| Los escaneos e imágenes no dan texto | El OCR está desactivado o `tesseract` no está instalado. | Instala `tesseract` (y `pdftoppm` para PDF) y añade `--ocr`, o define `CARTACOLIBRI_OCR=1`. |
| La respuesta dice NOT FOUND | Los archivos elegidos no contienen la información. Es a propósito: nunca adivina. | Comprueba que está elegido el grupo correcto, reformula la pregunta o añade al grupo los archivos que faltan. |
| El navegador web-grab no se abre | Falta un componente del sistema. | Linux: instala `libwebkit2gtk-4.1`. Windows: instala el runtime de WebView2. Mientras tanto, `cartacolibri grab URL` funciona sin él. |
| Tu propio script recibe `403 missing X-Colibri-UI header` | Es una comprobación de seguridad, no un fallo. | Envía la cabecera `X-Colibri-UI: 1` en cada llamada a `/carta/*`. |
| El índice parece roto: resultados raros, archivos que faltan, un error sobre la base de datos | El archivo del índice se dañó (por ejemplo por un fallo o un disco lleno) o se desincronizó de tus carpetas. | Abre **Estadísticas → Comprobar / Reparar**, o ejecuta `cartacolibri verify --repair`. Reconstruye el índice a partir de tus archivos; tus etiquetas, notas y grupos se conservan. |
| Se omitió un archivo por ser «demasiado lento» | Leerlo superó el límite de tiempo (120 segundos por defecto), normalmente un PDF enorme o dañado, o un escaneo muy grande. | Sube el límite, por ejemplo `CARTACOLIBRI_EXTRACT_TIMEOUT=600`, y luego **Actualizar índice**. O divide / vuelve a exportar el archivo. El motivo aparece en «Archivos omitidos». |
| «AI engine not running … (404)» | La dirección apunta a algo que no es el motor, o no hay ningún modelo cargado. | Abre ⚙, pulsa «Buscar el motor» y elige la dirección que aparece; valen `…:8000` y `…:8000/v1`. Comprueba que haya un modelo cargado en Colibri Companion. |

## Glosario en palabras sencillas

- **Índice** — Un catálogo de las palabras de tus archivos, guardado para que una búsqueda tarde un parpadeo en vez de releerlo todo.
- **RAG** — «Retrieval-augmented generation»: primero se encuentran los pasajes relevantes en tus archivos y luego la IA responde usando solo esos.
- **Cita [S1]** — Una marca como [S1] o [S2] en una respuesta. Apunta al archivo de origen de esa frase, para que puedas comprobarlo.
- **Grupo** — Una lista con nombre de archivos (un proyecto, un tema) en la que puedes buscar o preguntar una y otra vez.
- **Gateway (pasarela)** — La pequeña dirección web (por defecto `http://127.0.0.1:8000`) por la que CartaColibri habla con el motor Colibrì.
- **Instantánea (snapshot)** — Una copia HTML guardada de una página web, hecha cada vez que la guardas con web-grab, para conservar lo que decía ese día.
- **Watch (vigilancia)** — Dos cosas: `cartacolibri watch` mantiene tu índice al día, y `cartacolibri webwatch` vuelve a descargar las páginas que sigues y muestra qué cambió.

## Privacidad y seguridad

- **Dónde se guarda cada cosa.** Todo lo que escribe CartaColibri vive en una sola carpeta, `<home>`: por defecto `~/.cartacolibri`, o la carpeta de `CARTACOLIBRI_HOME`. Dentro: `index.sqlite` (el índice de búsqueda), `groups.json`, `library/uploads/` (los archivos que subes), `outputs/` (los resultados que elegiste guardar), `snapshots/` y `web.json` (las páginas web guardadas), `highlights.json`, `watch.json`, `settings.json` y `clip.token` (un secreto para el bookmarklet: no lo compartas).
- **Tus originales son de solo lectura.** CartaColibri lee tus documentos y nunca los modifica, mueve ni borra.
- **La página es solo local.** El servidor escucha únicamente en `127.0.0.1`, así que otros ordenadores de tu red no pueden alcanzarlo. También rechaza las peticiones cuya dirección u origen no sea local.
- **La cabecera `X-Colibri-UI`.** Cada llamada de la página a su propio servidor lleva esta cabecera. Una página web que visites en otra pestaña no puede añadirla, así que no puede hacer que tu navegador toque la aplicación local a tus espaldas.
- **Nada sale de `127.0.0.1`, salvo lo que tú pides.** Sin telemetría, sin analítica, sin nube. web-grab solo descarga las direcciones que le das (y las páginas que elegiste vigilar), y `cartacolibri doctor --check-update` pide a api.github.com la lista de versiones solo cuando lo ejecutas. El sitio de presentación tampoco carga nada de otros servidores.
- **El historial viene desactivado.** El historial del navegador web-grab solo existe si lo activas (`cartacolibri history on`), se queda en tu disco, y `cartacolibri history clear` lo borra.

## Estado real

CartaColibri está en la versión **0.2** (primera versión estable): funciona, pero espera algunas asperezas y guarda copias de seguridad de lo importante. Linux es la plataforma mejor probada: allí el navegador web-grab se autoprueba en CI. En **Windows y macOS** el navegador se compila en CI, pero **nunca se ha ejecutado a mano**. Las comprobaciones automáticas de GitHub (CI) pasan en Linux, Windows y macOS. Tus documentos están a salvo en cualquier caso, porque solo se leen. Las descargas portátiles para Linux, Windows y macOS están en la página **Releases** de GitHub.

## Seguridad

¿Has encontrado una vulnerabilidad? Infórmala en privado, como se describe en [SECURITY.md](../../SECURITY.md); por favor, no abras antes una incidencia pública. Cómo se defiende el servidor (solo loopback, cabecera `X-Colibri-UI`, sin direcciones privadas en web-grab, originales de solo lectura) está descrito en [docs/threat-model.md](../threat-model.md).

## Licencia y créditos

CartaColibri se publica bajo **licencia Apache-2.0**. Es una implementación Rust clean-room: habla con el motor [Colibrì](https://github.com/JustVugg/colibri) (JustVugg, Apache-2.0) solo a través de su pasarela HTTP pública y no contiene nada de su código. La capa de índice y búsqueda sigue el comportamiento descrito en el manual público de DocFetcher; no se usa código de DocFetcher. El navegador web-grab usa el webview del propio sistema operativo y no contiene código de Falkon.

**Alexandru-Ionuț Chiuță** · **Alexandru Dumbrava** (coautor)

## Más información

[Documentación completa](../cartacolibri.md) · [README del motor Colibrì](https://github.com/JustVugg/colibri) · [Contribuir](../../CONTRIBUTING.md) · [📄 Tutorial PDF ilustrado](CartaColibri-Tutorial.es.pdf)

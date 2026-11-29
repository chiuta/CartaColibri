# Balíčky kontextu

S vlastním enginem Colibri Companion (`corbul serve --packs DIR`) může CartaColibri znovu využít práci odvedenou na každém zdroji napříč voláními: shrň, pak extrahuj, pak porovnej nad týmiž dokumenty, aniž by se četly znovu.

- Zapneš to pomocí `--packs` (u každého příkazu, který bere `--url`) nebo `COLI_PACKS=1`.
- Každý zdroj promptu se stane balíčkem označeným svým názvem a krátkým #tagem místo štítku [S#] (štítek závisí na pořadí, takže by se stejný text od volání k volání lišil). Konec promptu přiřazuje každý #tag ke štítku [S#], takže citace a jejich kontroly fungují jako dřív.
- Každý engine bez `/v1/packs/complete` (colibri, Ollama, cloudové služby) se zjistí jednou a použije se běžný chat. Cloudové backendy `--provider` balíčky nikdy nedostanou.
- Odpověď je prosté textové doplnění bez chatové šablony modelu: malé modely vyladěné na instrukce mohou instrukce plnit hůře než v chatu. Ověř pomocí `--verify`.
- Na skutečných modelech zatím neměřeno.

Police lze udržet na poloviční velikosti a zkomprimovat spuštěním corbulu s `--packs-kv f16` a `--packs-compress` (zaokrouhlení F16 u každého řádku; komprese je bezeztrátová).

Pokud se zdroje do okna modelu nevejdou, `--packs-shrink` (nebo `COLI_PACKS_SHRINK=1`) dovolí corbulu zmenšit je na nejdůležitější řádky místo selhání. Informace se ztrácejí; viz `docs/SHRINK-MAP.md` v Colibri Companion.

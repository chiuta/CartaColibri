# Balíčky kontextu

S vlastním enginem Colibri Companion (`corbul serve --packs DIR`) může CartaColibri znovu využít práci odvedenou na každém zdroji napříč voláními: shrnout, pak vytěžit, pak porovnat nad stejnými dokumenty, aniž by se musely číst znovu.

- Zapnete to pomocí `--packs` (libovolný příkaz, který přijímá `--url`) nebo `COLI_PACKS=1`.
- Každý zdroj promptu se stane balíčkem s hlavičkou tvořenou jeho názvem a krátkým #tagem místo jeho štítku [S#] (štítek závisí na pozici, takže by se stejný text volání od volání lišil). Konec promptu mapuje každý #tag na jeho štítek [S#], takže citace a jejich kontroly fungují jako dřív.
- Každý engine bez `/v1/packs/complete` (colibri, Ollama, cloudové služby) se zjistí jednou a použije se běžný chat. Cloudové backendy `--provider` balíčky nikdy nedostanou.
- Odpověď je prosté textové doplnění, bez šablony chatu modelu: malé modely laděné na instrukce mohou instrukce plnit hůře než v chatu. Ověřte pomocí `--verify`.
- Na skutečných modelech zatím neměřeno.

Police lze udržovat na poloviční velikosti a komprimovat spuštěním corbulu s `--packs-kv f16` a `--packs-compress` (zaokrouhlení F16 u každého řádku; komprese je bezeztrátová).

Pokud se zdroje nevejdou do okna modelu, `--packs-shrink` (nebo `COLI_PACKS_SHRINK=1`) dovolí corbulu zmenšit je na nejdůležitější řádky místo selhání. Informace se tím ztrácí; viz `docs/SHRINK-MAP.md` v Colibri Companion.

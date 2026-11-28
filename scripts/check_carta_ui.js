// node scripts/check_carta_ui.js — syntax of assets/carta.html's script, 8-language completeness, keys used exist,
// informal address (no formal pronouns) — run in CI with Node >= 24.
const fs = require('fs'), path = require('path');
const root = path.join(__dirname, '..');
const html = fs.readFileSync(path.join(root, 'assets', 'carta.html'), 'utf8');
const js = html.match(/<script>([\s\S]*)<\/script>/)[1];
new Function(js);                                              // throws on a syntax error
const D = eval('({' + js.match(/const D=\{([\s\S]*?)\n\};\nlet LANG/)[1] + '})');
const langs = ['en', 'ro', 'fr', 'it', 'es', 'pt', 'de', 'hu'];
let bad = 0;
for (const [k, v] of Object.entries(D)) for (const l of langs) if (!v[l] || !v[l].trim()) { console.error('missing', k, l); bad++; }
const used = new Set([...html.matchAll(/data-(?:i|ph|al|h)="(\w+)"/g)].map(x => x[1]));
[...js.matchAll(/\b[TF]\('(\w+)'[,)]/g)].forEach(x => used.add(x[1]));
for (const k of used) if (!D[k]) { console.error('undefined key', k); bad++; }
const formal = /dumneavoastră|\bvous\b|\bSie\b|\bIhre?\b|\bLei\b|\busted\b|\bvocê\b|\bÖn\b/;
for (const [k, v] of Object.entries(D)) for (const l of langs) if (formal.test(v[l])) { console.error('formal address', k, l); bad++; }
const site = fs.readFileSync(path.join(root, 'site-carta', 'index.html'), 'utf8').match(/<script>([\s\S]*)<\/script>/)[1];
new Function(site);
// an id used twice makes the second handler silently replace the first (a real bug once)
const seen = {};
for (const m of html.split('<script>')[0].matchAll(/\bid="([^"]+)"/g)) { if (seen[m[1]]) { console.error('duplicate id', m[1]); bad++; } seen[m[1]] = 1; }
// the 19 added languages: one file each, every interface key present, no English left over by accident
const extra = ['uk', 'tr', 'crh', 'ru', 'sr', 'sk', 'bg', 'hr', 'el', 'yi', 'cs', 'pl', 'hy', 'rue', 'sq', 'mk', 'rmy', 'eo', 'la'];
const listed = js.match(/EXTRA=new Set\(\[([^\]]*)\]\)/)[1].match(/'(\w+)'/g).map(x => x.slice(1, -1));
if (listed.join() !== extra.join()) { console.error('EXTRA languages in carta.html differ from the expected 19'); bad++; }
for (const l of extra) {
  const f = path.join(root, 'i18n', l + '.json');
  if (!fs.existsSync(f)) { console.error('missing', f); bad++; continue; }
  const t = JSON.parse(fs.readFileSync(f, 'utf8'));
  let same = 0;
  for (const k of Object.keys(D)) {
    const v = t['u:' + k];
    if (!v || !v.trim()) { console.error('missing', k, l); bad++; } else if (v === D[k].en && D[k].en.length > 12) same++;
  }
  if (same > Object.keys(D).length * 0.15) { console.error(l, 'has', same, 'interface texts still in English'); bad++; }
}
if (bad) process.exit(1);
console.log(`carta.html ok: ${Object.keys(D).length} strings x ${langs.length + extra.length} languages`);

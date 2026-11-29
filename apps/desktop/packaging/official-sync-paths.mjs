// La CORRESPONDANCE des places, du clone du chantier (`Tentacle-Coeur` : `desktop/`, `ui/crates/`) au dépôt
// officiel (`Tentacle-TV`, rangé le 29/11 : tout le bureau Rust dans `apps/desktop/`, le moteur à la racine,
// plus de `ui/`), et la réécriture des chemins qu'elle demande dans ce qui est recopié. Pure (aucune
// entrée-sortie), essais : `node --test desktop/packaging/official-sync-paths.test.mjs`.
//
// Le clone garde SA forme jusqu'à la fin de la vague 4H : c'est ici, et seulement ici, qu'elle devient
// celle du dépôt officiel. Quatre règles, dans cet ordre, sur les fichiers TEXTE déplacés :
//  1. les chemins RELATIFS qui sortent de leur arbre vers la racine (`../../../versions.json`,
//     `../core/crates/…`) gagnent les niveaux du déplacement, et leur suite suit la correspondance ;
//  2. les montées JUSQU'À LA RACINE (`$(dirname "$0")/../..`, `parents[2]`, `"../.."` d'un module)
//     gagnent les mêmes niveaux ;
//  3. les MENTIONS d'un chemin depuis la racine (`desktop/run.sh`, `$root/desktop/…`,
//     `ui/crates/tentacle-client`) prennent leur nouvelle place — scripts, carnets ; dans le Rust, les COMMENTAIRES
//     seulement (une chaîne allongée déborderait des 120 colonnes de rustfmt, et `"apps/desktop/vendor/"` contient
//     déjà `"desktop/vendor/"`) ;
//  4. quelques réécritures NOMMÉES (`SPECIAL`) que rien de général ne couvre : chacune doit s'appliquer,
//     sinon la synchronisation s'arrête (le clone a changé la ligne : la règle est à revoir).
import { posix } from 'node:path';

/** Les places qui CHANGENT (clone → dépôt officiel) ; tout autre chemin recopié garde la sienne. */
export const MOVED = [
  // Les traductions aplaties que le kit embarque : elles vivent désormais À CÔTÉ de lui.
  ['ui/crates/tentacle-shell/src/i18n/generated', 'apps/desktop/crates/tentacle-gpui-kit/src/i18n/generated'],
  ['ui/crates/tentacle-client', 'apps/desktop/crates/tentacle-client'],
  ['ui/crates/tentacle-updater', 'apps/desktop/crates/tentacle-updater'],
  ['desktop', 'apps/desktop'],
];

/** La place d'un chemin du clone dans le dépôt officiel. */
export function placeOf(path) {
  for (const [from, to] of MOVED) {
    if (path === from || path.startsWith(`${from}/`)) return to + path.slice(from.length);
  }
  return path;
}

const depth = (dir) => (dir === '.' || dir === '' ? 0 : dir.split('/').length);

/** Les niveaux que gagne un fichier déplacé (0 s'il garde sa place). */
export function shiftOf(path) {
  return depth(posix.dirname(placeOf(path))) - depth(posix.dirname(path));
}

/** Recopiés à l'octet : les copies de crates publiées, les données de référence de la recette, la synchro elle-même
 *  (ses essais parlent des DEUX formes), les traductions générées (des données). */
const VERBATIM = [/^desktop\/vendor\//, /^desktop\/recette\/ref\//, /^desktop\/packaging\/official-sync[^/]*$/, /^ui\/crates\/tentacle-shell\//];
const TEXT = /\.(rs|toml|sh|mjs|js|py|md|txt|tsv|ps1|in|env|yml|yaml)$|(^|\/)[^./]+$/;

/** Le fichier du clone est-il réécrit (texte, hors des copies à l'octet) ? */
export function rewritable(path) {
  return TEXT.test(path) && !VERBATIM.some((re) => re.test(path));
}

const ROOT_ENTRY = '(?:versions\\.json|LICENSE[\\w.-]*|(?:apps|core|packages|brand|ui|docs|changelogs|\\.github|desktop|node_modules|stacks|store-assets)/)';
// 1. Un chemin relatif qui sort de son arbre : `include_str!("…")` et `path = "…"` ont pour base le dossier du
// fichier (on les remet au plus court) ; les autres (`CARGO_MANIFEST_DIR`, `join(here, …)`) gagnent les niveaux.
const RELATIVE = new RegExp(`(include_(?:str|bytes)!\\(\\s*"|\\bpath\\s*=\\s*")?((?:\\.\\./)+)(${ROOT_ENTRY}[^\\s"'\`)\\]},;]*)`, 'g');
// 2. Les montées jusqu'à la racine.
const SHELL_CLIMB = /((?:dirname "\$0"\)|dirname "\$\{BASH_SOURCE\[0\]\}"\)|\$here|\$HERE|\$\{here\})\/)(\.\.(?:\/\.\.)*)(?=["')\s]|$)/gm;
const MODULE_CLIMB = /(["'])(\.\.(?:\/\.\.)*)\1/g;
const PY_CLIMB = /parents\[(\d+)\]/g;
// 3. Une mention depuis la racine : jamais collée à un nom (`tentacle-desktop/`, `updates/desktop/`), et seulement
// vers ce que le bureau contient (`desktop/windowGlassSidebar.css` est un fichier du web, relatif à son dossier).
const DESKTOP_ENTRY = '(?:crates|packaging|bench|tools|recette|vendor|run\\.sh|Cargo\\.(?:toml|lock))';
const MENTION = new RegExp('(^|[\\s"\'`(=:,[{<]|\\$root/|\\$repo/|\\$ROOT/|\\$\\{root\\}/|\\$\\{repo\\}/)' +
  `(desktop/(?=${DESKTOP_ENTRY}(?:[/\\s\`'")\\],.;:]|$)|[\\s\`'")\\],.;:]|$)|` +
  'ui/crates/tentacle-(?:client|updater)\\b|ui/crates/tentacle-shell/src/i18n/generated\\b)', 'gm');

const ups = (n) => Array.from({ length: n }, () => '..').join('/');

/** Les réécritures nommées : `[fichier du clone, avant, après]` — chacune DOIT s'appliquer. */
export const SPECIAL = [
  // Le contrôle passe dans l'espace du bureau par son nom de dossier, sans barre.
  ['desktop/packaging/check.sh', '\n  cd desktop\n', '\n  cd apps/desktop\n'],
  // La garde F-13 relève les fichiers suivis sous `core/` et sous le bureau…
  ['desktop/tools/extension-traces-check.mjs', '"core", "desktop"]', '"core", "apps/desktop"]'],
  // … hors les traductions aplaties du web, des DONNÉES qui vivent ici à côté du kit (au clone, hors de sa portée).
  ['desktop/tools/extension-traces-check.mjs', '"apps/desktop/recette/ref/"];',
    '"apps/desktop/recette/ref/",\n  // Dépôt officiel : les traductions APLATIES du web que le kit embarque (données, `official-sync-paths.mjs`).\n' +
    '  "apps/desktop/crates/tentacle-gpui-kit/src/i18n/generated/"];'],
  // La façade et la mise à jour vivent dans `apps/desktop/crates/` mais restent de l'espace RACINE (le moteur :
  // ses lints, ses essais, `check.sh --core`) : l'espace du bureau les écarte, sinon son `crates/*` les prendrait.
  ['desktop/Cargo.toml', '\nexclude = ["vendor"]\n',
    '\n# Dépôt officiel : `crates/tentacle-client` et `crates/tentacle-updater` sont de l\'espace RACINE (le moteur).\n' +
    'exclude = ["vendor", "crates/tentacle-client", "crates/tentacle-updater"]\n'],
];

/** Le texte d'un fichier du clone, réécrit pour sa place dans le dépôt officiel. `hits` reçoit les règles nommées appliquées. */
export function rewriteText(path, text, hits = new Set()) {
  const shift = shiftOf(path);
  const dir = posix.dirname(path);
  const targetDir = posix.dirname(placeOf(path));
  let out = text.replace(RELATIVE, (match, base, climb, rest) => {
    const mapped = placeOf(rest);
    if (shift === 0 && mapped === rest) return match;
    if (base) {
      const resolved = posix.normalize(posix.join(targetDir, `${'../'.repeat(shift)}${climb}${mapped}`));
      if (!resolved.startsWith('..')) return `${base}${posix.relative(targetDir, resolved) || '.'}`;
    }
    return `${base ?? ''}${'../'.repeat(shift)}${climb}${mapped}`;
  });
  if (shift > 0) {
    const atRoot = (chain) => chain.split('/').length === depth(dir);
    out = out.replace(SHELL_CLIMB, (match, lead, chain) => (atRoot(chain) ? `${lead}${ups(depth(dir) + shift)}` : match));
    out = out.split('\n').map((line) => {
      if (/import\.meta\.url|__dirname/.test(line)) {
        line = line.replace(MODULE_CLIMB, (m, q, chain) => (atRoot(chain) ? `${q}${ups(depth(dir) + shift)}${q}` : m));
      }
      if (/__file__/.test(line)) {
        line = line.replace(PY_CLIMB, (m, k) => (Number(k) === depth(dir) ? `parents[${Number(k) + shift}]` : m));
      }
      return line;
    }).join('\n');
  }
  out = path.endsWith('.rs') ? out.split('\n').map((line) => (/^\s*\/\//.test(line) ? mapMentions(line) : line)).join('\n') : mapMentions(out);
  for (const [file, before, after] of SPECIAL) {
    if (file !== path) continue;
    if (!out.includes(before)) throw new Error(`la réécriture nommée de ${file} ne s'applique plus (« ${before.trim()} » absent) : le clone a changé ce fichier, la règle est à revoir`);
    out = out.split(before).join(after);
    hits.add(file);
  }
  return out;
}

/** Les mentions d'un chemin depuis la racine, à leur nouvelle place (règle 3, seule). */
export function mapMentions(text) {
  return text.replace(MENTION, (match, lead, mentioned) => `${lead}${mentioned === 'desktop/' ? 'apps/desktop/' : placeOf(mentioned)}`);
}

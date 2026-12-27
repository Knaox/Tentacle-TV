// Ce qu'un changement demande au contrôle du RUST (`apps/desktop/packaging/check.sh`) : rien, le bureau
// seul, ou tout (moteur + bureau). Zéro dépendance, testée hors ligne (test/rust-scope.test.mjs).
// Lue par le crochet `pre-push` et par `quality.yml` — une seule règle pour les deux.
//
// Le bureau GPUI (`apps/desktop/`) dépend du moteur (`core/`) et de sa façade : un changement du
// moteur, de la façade ou de la mise à jour (`apps/desktop/crates/tentacle-{client,updater}` : de
// l'espace cargo RACINE, contrôlées avec le moteur), de la chaîne (`rust-toolchain.toml`) ou de
// l'espace racine rejoue tout ; un changement ailleurs sous `apps/desktop/` ne rejoue que le bureau. Les carnets (`*.md`) et les
// ressources du paquet (icônes, visuels, DLL) ne compilent rien.

const ALL = [/^core\//, /^apps\/desktop\/crates\/tentacle-(client|updater)\//, /^Cargo\.(toml|lock)$/, /^rust-toolchain\.toml$/, /^rustfmt\.toml$/, /^\.cargo\//];
const DESKTOP = [/^apps\/desktop\//];
const INERT = [/\.md$/, /^apps\/desktop\/packaging\/(icons|windows\/msix|windows\/mpv)\//];

/** 'none' | 'desktop' | 'all' pour une liste de chemins changés (relatifs à la racine). */
export function rustScope(paths) {
  let scope = 'none';
  for (const path of paths) {
    if (INERT.some((re) => re.test(path))) continue;
    if (ALL.some((re) => re.test(path))) return 'all';
    if (DESKTOP.some((re) => re.test(path))) scope = 'desktop';
  }
  return scope;
}

/** L'argument de `check.sh` pour une portée (null : rien à contrôler). */
export function checkArgument(scope) {
  if (scope === 'none') return null;
  return scope === 'desktop' ? '--desktop' : 'all';
}

// CE QUE JOUE LA CI, MORCEAU PAR MORCEAU (27/12) : à la suite sur un Mac, le contrôle prenait de 59 à 88 min ; chaque morceau
// sur SA machine, en même temps, la qualité dure ce que dure le plus long. Les morceaux sont ceux de `check.sh --part`.
//
// Le MOTEUR se juge sous Linux : il n'a aucun code propre à macOS, et le `rustc` de ses essais demande 10 à 11 Go — un Mac de
// GitHub en a 7 (17 à 20 min de va-et-vient avec le disque, DEUX fois), un Linux 16, et un cœur de plus. Le BUREAU reste sur
// macOS, sa plateforme première (verre natif, vidéo) ; la mise à jour y repasse avec lui (`updater`) : elle a du code de Mac.
//
// DES MAC INTEL (`macos-15-intel`), pas Apple Silicon : GitHub manque de ces derniers depuis novembre 2026, et ANNULE un job
// resté 15 à 20 min sans machine (« not acquired by Runner », vécu deux fois le 27/12). Les Intel sont un autre parc, à 14 Go.
// Clippy y juge quand même le code d'Apple Silicon, celui qu'on livre d'abord (`targets`, `check.sh`) ; les essais, qui
// s'exécutent, tournent en Intel. Fin de ce parc annoncée pour août 2027 : revenir alors à Apple Silicon.
const ENGINE_PARTS = [
  { name: 'moteur · clippy', parts: 'core-lint', runner: 'ubuntu-latest', cache: 'core-lint' },
  { name: 'moteur · essais', parts: 'core-tests', runner: 'ubuntu-latest', cache: 'core-tests' },
  { name: 'moteur · essais, ordre des clés', parts: 'core-tests-order', runner: 'ubuntu-latest', cache: 'core-tests-order' },
];
const DESKTOP_PARTS = [
  { name: 'bureau · clippy', parts: 'desktop-lint', runner: 'macos-15-intel', targets: 'aarch64-apple-darwin', cache: 'desktop-lint-intel' },
  { name: 'bureau · essais', parts: 'desktop-tests', runner: 'macos-15-intel', cache: 'desktop-tests-intel' },
];

/** Les lignes de la matrice de `quality.yml` pour une portée (vide : rien à contrôler). */
export function checkMatrix(scope) {
  if (scope === 'none') return [];
  if (scope === 'desktop') return DESKTOP_PARTS;
  const [lint, ...others] = DESKTOP_PARTS;
  return [...ENGINE_PARTS, { ...lint, parts: `updater ${lint.parts}` }, ...others];
}

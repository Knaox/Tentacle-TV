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

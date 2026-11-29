// Ce qu'un changement demande au contrôle du RUST (`desktop/packaging/check.sh`) : rien, le bureau
// seul, ou tout (moteur + bureau). Zéro dépendance, testée hors ligne (test/rust-scope.test.mjs).
// Lue par le crochet `pre-push` et par `quality.yml` — une seule règle pour les deux.
//
// Le bureau GPUI (`desktop/`) dépend du moteur (`core/`) et de sa façade (`ui/crates/`) : un
// changement du moteur, de la chaîne (`rust-toolchain.toml`) ou de l'espace cargo racine rejoue
// tout ; un changement sous `desktop/` seul ne rejoue que le bureau. Les carnets (`*.md`) et les
// ressources du paquet (icônes, visuels, DLL) ne compilent rien.

const ALL = [/^core\//, /^ui\/crates\//, /^Cargo\.(toml|lock)$/, /^rust-toolchain\.toml$/, /^rustfmt\.toml$/, /^\.cargo\//];
const DESKTOP = [/^desktop\//];
const INERT = [/\.md$/, /^desktop\/packaging\/(icons|windows\/msix|windows\/mpv)\//];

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

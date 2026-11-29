// La RÈGLE de la synchronisation du bureau GPUI, du clone du chantier (`Tentacle-Coeur`) vers le
// dépôt officiel (`Tentacle-TV`) : quels chemins sont recopiés tels quels, et comment l'espace
// cargo RACINE est dérivé pour le dépôt officiel, qui n'a pas l'interface Dioxus du clone.
// Pure (aucune entrée-sortie), essais : `node --test desktop/packaging/official-sync.test.mjs`. La PLACE de
// chaque chemin dans le dépôt officiel (rangé le 29/11 : `apps/desktop/`) : `official-sync-paths.mjs`.
import { mapMentions, placeOf } from './official-sync-paths.mjs';

/** Recopiés depuis le commit du clone (le dépôt officiel n'y retouche jamais), À LEUR PLACE (`placeOf`) :
 *  chemins du CLONE. */
export const MIRRORED = [
  'core',
  'desktop',
  'ui/crates/tentacle-client',
  'ui/crates/tentacle-updater',
  // Les traductions APLATIES que le kit du bureau embarque (`tentacle-gpui-kit/src/i18n/catalog.rs`),
  // générées dans le clone depuis SES locales TypeScript (`ui/tools/gen-i18n.mjs`) : le dépôt officiel
  // reçoit la table, jamais les retouches du clone à `packages/shared`.
  'ui/crates/tentacle-shell/src/i18n/generated',
  'rust-toolchain.toml',
  'rustfmt.toml',
  '.cargo/config.toml',
  '.github/scripts/lib/desktop-feed.mjs',
  '.github/scripts/lib/desktop-feed-sign.mjs',
  '.github/scripts/test/desktop-feed.test.mjs',
  'docs/EXTENSIONS-VUES.md',
  'docs/FAMILLE-DIRECT.md',
];

/** Les crates de `ui/crates/` que le dépôt officiel reçoit : les membres EXPLICITES de son espace racine
 *  (chemins du clone ; à leur place, elles vivent dans `apps/desktop/crates/`). */
export const UI_CRATES = MIRRORED.filter((p) => /^ui\/crates\/[^/]+$/.test(p));

/** Dérivés par cette règle (Cargo.toml) et par cargo lui-même (Cargo.lock, élagué). */
export const DERIVED = ['Cargo.toml', 'Cargo.lock'];

export const DERIVED_HEADER = [
  '# ⚠️ FICHIER DÉRIVÉ — ne pas le retoucher ici : il est réécrit par la synchronisation',
  '# (`apps/desktop/packaging/official-sync.mjs`) depuis le `Cargo.toml` du clone du chantier',
  '# (`Tentacle-Coeur`), SANS ses `[patch.crates-io]` (les copies de Blitz de l’interface Dioxus,',
  '# `ui/vendor/`, qui n’entrent pas dans ce dépôt), ni ses crates Dioxus, ni les réglages de profil',
  '# des crates qui ne sont plus au verrou ; ses chemins à leur place d’ici (`apps/desktop/`). Le',
  '# verrou (`Cargo.lock`) est celui du clone élagué par cargo : mêmes versions.',
  '',
].join('\n');

/** Découpe un manifeste TOML en blocs : le préambule, puis un bloc par en-tête `[...]` en début de ligne. */
export function tomlSections(text) {
  const lines = text.split('\n');
  const sections = [{ header: null, lines: [] }];
  for (const line of lines) {
    const m = /^\[([^\]]+)\]\s*$/.exec(line);
    if (!m) {
      sections[sections.length - 1].lines.push(line);
      continue;
    }
    // Les commentaires collés au-dessus d'un en-tête l'annoncent : ils vont avec LUI.
    const prev = sections[sections.length - 1].lines;
    const lead = [];
    while (prev.length && /^\s*#/.test(prev[prev.length - 1])) lead.unshift(prev.pop());
    sections.push({ header: m[1].trim(), lines: [...lead, line] });
  }
  return sections;
}

/**
 * Le `Cargo.toml` racine du dépôt officiel, d'après celui du clone : sans `[patch.crates-io]`,
 * sans les `[profile.<p>.package.<crate>]` dont la crate n'est pas dans `lockedNames` (si donné),
 * sans les crates de `ui/` qui ne viennent pas, ses chemins à leur place (`placeOf`), avec l'en-tête
 * « dérivé ». Les commentaires qui PRÉCÈDENT un bloc retiré partent avec lui.
 */
export function deriveRootManifest(text, lockedNames = null) {
  const sections = tomlSections(text);
  const kept = [];
  for (const section of sections) {
    const h = section.header;
    const prof = h && /^profile\.[^.]+\.package\.(.+)$/.exec(h);
    const drop =
      h === 'patch.crates-io' ||
      (prof && lockedNames && !lockedNames.has(prof[1].replace(/^"|"$/g, '')));
    if (drop) continue; // son commentaire d'annonce part avec lui (`tomlSections`)
    // `ui/crates/*` désignerait aussi un dossier qui n'est pas une crate (les traductions générées
    // de `tentacle-shell`) : les membres de `ui/` sont nommés un par un, à leur place.
    const workspace = (l) => {
      if (/^members\s*=/.test(l)) return l.replace('"ui/crates/*"', UI_CRATES.map((c) => `"${placeOf(c)}"`).join(', '));
      if (/^exclude\s*=/.test(l)) return l.replace('"desktop"', `"${placeOf('desktop')}"`);
      return l;
    };
    // Une crate de `ui/` qui ne vient pas (l'interface Dioxus) n'a rien à faire dans les dépendances.
    const absent = (l) => {
      const path = /^[A-Za-z0-9_-]+\s*=\s*\{[^}]*\bpath\s*=\s*"(ui\/[^"]+)"/.exec(l)?.[1];
      return path !== undefined && placeOf(path) === path;
    };
    const lines = h === 'workspace' ? section.lines.map(workspace)
      : h === 'workspace.dependencies' ? section.lines.filter((l) => !absent(l))
        : section.lines;
    kept.push({ header: h, lines: [...lines] });
  }
  const body = mapMentions(kept.map((s) => s.lines.join('\n')).join('\n')).replace(/\n{3,}/g, '\n\n').trimEnd();
  return `${DERIVED_HEADER}${body}\n`;
}

/** Les paquets d'un `Cargo.lock` : « nom version » → source (vide pour une crate du dépôt). */
export function lockPackages(text) {
  const out = new Map();
  for (const block of text.split(/\n\[\[package\]\]\n/).slice(1)) {
    const name = /^name = "([^"]+)"/m.exec(block)?.[1];
    const version = /^version = "([^"]+)"/m.exec(block)?.[1];
    const source = /^source = "([^"]+)"/m.exec(block)?.[1] ?? '';
    const checksum = /^checksum = "([^"]+)"/m.exec(block)?.[1] ?? '';
    if (name && version) out.set(`${name} ${version}`, `${source} ${checksum}`.trim());
  }
  return out;
}

/** Les écarts d'un verrou élagué : tout paquet qui n'est pas, À L'IDENTIQUE, dans celui du clone. */
export function lockSubsetProblems(cloneLock, derivedLock) {
  const clone = lockPackages(cloneLock);
  const problems = [];
  for (const [key, origin] of lockPackages(derivedLock)) {
    if (!clone.has(key)) problems.push(`${key} : absent du verrou du clone (ajouté ou monté)`);
    else if (clone.get(key) !== origin) problems.push(`${key} : source ou empreinte différente`);
  }
  return problems;
}

/** Les noms de crates d'un verrou (pour élaguer les réglages de profil). */
export function lockNames(text) {
  return new Set([...lockPackages(text).keys()].map((k) => k.split(' ')[0]));
}

/** Les dates à poser après la recopie (`[chemin, date]`) : un fichier au contenu INCHANGÉ retrouve
 *  la sienne (cargo n'a rien à refaire pour lui), un fichier changé ou nouveau prend `now` — jamais
 *  la date du commit que pose `git archive` : plus ancienne qu'une construction déjà faite, elle
 *  cacherait le changement à cargo, et le binaire ne suivrait plus ses sources. */
export function mtimePlan(previous, present, changed, now) {
  return present.map((file) => {
    const before = previous.get(file);
    return [file, changed.has(file) || before === undefined ? now : before];
  });
}

/** Les dates des DOSSIERS après la recopie : un dossier qui garde les mêmes entrées retrouve la sienne,
 *  un dossier nouveau ou dont une entrée est partie ou arrivée prend `now`. Un `build.rs` qui surveille
 *  un dossier (`rerun-if-changed=assets/icons`) relit ces dates : sans elles, toute synchronisation,
 *  même sans rien changer au code, recompilait le kit et tout ce qui en dépend. */
export function dirMtimePlan(previous, current, now) {
  return [...current].map(([dir, children]) => {
    const before = previous.get(dir);
    const same = before !== undefined && before.children.length === children.length &&
      before.children.every((name, i) => name === children[i]);
    return [dir, same ? before.mtime : now];
  });
}

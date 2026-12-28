// Le FLUX DE LIVRAISON du bureau sous Linux — crans `test` (canal `beta`) et `store` (canal
// `stable`) de desktop.yml (job `release-feed`, décision de Damien du 07/12). Pur, zéro
// dépendance, testé hors ligne (test/desktop-feed-release.test.mjs) ; la décision du manifeste
// reste `desktop-feed.mjs` (`deliveryManifest`), la signature `desktop-feed-sign.mjs`.
//
// OÙ. Un fichier par canal sur `main`, poussé par la CI EN DERNIER (après la Release et le
// manifeste d'Electron) : `updates/desktop/<canal>.json`, lu par l'app à l'adresse COMPILÉE
// `<TENTACLE_UPDATE_FEED_BASE>/<canal>.json` (`apps/desktop/packaging/update-defaults.env`).
//
// QUOI. Les VRAIES archives de la Release `desktop-vX.Y.Z` : chaque format présent dans son
// `SHA256SUMS` (AppImage, deb, rpm, pacman), avec l'adresse de téléchargement de la Release,
// l'empreinte de `SHA256SUMS` et la taille que la Release annonce. Niveau `normal` ; OBLIGATOIRE
// (cran store, entrée `mandatory`, 25/12), le flux porte en plus un PLANCHER à cette version : tout
// appareil plus ancien bloque. Le plancher et la dernière importante en service sont REPORTÉS par
// `deliveryManifest` : une livraison normale suivante garde l'obligatoire de celle-ci.
//
// LA BÊTA SUIT LA STABLE (28/12). Le cran store publie DEUX flux : `stable`, puis `beta` avec les
// mêmes archives. Il remplace les fichiers de la Release sous leurs noms : sans cela, `beta.json`
// garderait les empreintes des fichiers disparus (téléchargement refusé) et une app bêta se dirait à
// jour, une version derrière la stable. Une bêta déjà en avance n'est pas touchée (`betaAhead`). Le
// paquet reste compilé `stable` : l'app bêta retient son canal elle-même (`app_update/beta.rs`).
import { releaseLabel } from './desktop-feed.mjs';
import { compareVersions, isVersion } from './versions.mjs';

/** Le cran de desktop.yml → le canal compilé dans l'app (TENTACLE_UPDATE_CHANNEL). */
export const RELEASE_CHANNEL_OF = Object.freeze({ test: 'beta', store: 'stable' });

/** POURQUOI une version obligatoire bloque (l'écran plein de l'app, signé avec le flux). */
export const RELEASE_MANDATORY_REASON = Object.freeze({
  fr: 'Cette version remplace toutes les précédentes : installez-la pour continuer à utiliser Tentacle.',
  en: 'This version replaces all earlier ones: install it to keep using Tentacle.',
});

/** Ce qu'une livraison obligatoire ajoute à la décision du flux : son plancher et sa raison. */
export const mandatoryDecision = (mandatory, version) =>
  (mandatory ? { mandatoryBelow: version, reason: RELEASE_MANDATORY_REASON } : {});

/** Le canal d'un cran, ou une erreur (le cran dev a son propre flux, `desktop-feed-dev.mjs`). */
export function releaseChannel(cran) {
  const channel = RELEASE_CHANNEL_OF[cran];
  if (!channel) throw new Error(`cran « ${cran ?? ''} » : le flux de livraison ne vaut qu'aux crans test et store`);
  return channel;
}

/** Les flux qu'un cran publie, dans l'ordre : au cran store, la bêta suit la stable. */
export const RELEASE_FEEDS_OF = Object.freeze({ test: Object.freeze(['beta']), store: Object.freeze(['stable', 'beta']) });

/** Le flux demandé (`--feed`), ou celui du cran ; une erreur si ce cran ne le publie pas. */
export function releaseFeed(cran, feed) {
  const channel = releaseChannel(cran);
  if (!feed) return channel;
  if (!RELEASE_FEEDS_OF[cran].includes(feed)) throw new Error(`cran « ${cran} » : il ne publie pas le flux « ${feed} »`);
  return feed;
}

/**
 * La bêta en service est-elle EN AVANCE sur la stable livrée ? Une version plus haute, ou la même
 * avec un build plus récent. Rien n'est alors publié : ses appareils ont mieux que cette stable.
 */
export function betaAhead({ served, version, build }) {
  if (!isVersion(served?.version)) return false;
  const order = compareVersions(served.version, version);
  return order > 0 || (order === 0 && Number.isSafeInteger(served.build) && served.build > build);
}

/** Le fichier du flux d'un canal, dans le dépôt (sur `main`). */
export const releaseFeedFile = (channel) => `updates/desktop/${channel}.json`;

/** Les affectations `NOM="valeur"` de `update-defaults.env` (ni substitution, ni `export`). */
export function parseDefaults(text) {
  const values = {};
  for (const line of String(text ?? '').split('\n')) {
    const match = /^([A-Z][A-Z0-9_]*)=(?:"([^"]*)"|'([^']*)'|(\S*))\s*$/.exec(line.trim());
    if (match) values[match[1]] = match[2] ?? match[3] ?? match[4] ?? '';
  }
  return values;
}

/** L'adresse du flux d'un canal — celle que le paquet COMPILE, à vie. */
export function releaseFeedUrl(base, channel) {
  if (!/^https:\/\/[^/@\s]+\/\S*[^/]$/.test(base ?? '')) {
    throw new Error(`TENTACLE_UPDATE_FEED_BASE « ${base ?? ''} » : une adresse https sans « / » final est attendue`);
  }
  return `${base}/${channel}.json`;
}

/** L'adresse de téléchargement d'un asset de la Release (celle que l'app suivra). */
export function releaseAssetUrl(repo, tag, name) {
  if (!/^[\w.-]+\/[\w.-]+$/.test(repo ?? '')) throw new Error(`dépôt illisible : « ${repo ?? ''} »`);
  return `https://github.com/${repo}/releases/download/${encodeURIComponent(tag)}/${encodeURIComponent(name)}`;
}

/** La page de la Release (notes et téléchargement à la main). */
export const releasePageUrl = (repo, tag) => `https://github.com/${repo}/releases/tag/${encodeURIComponent(tag)}`;

/** `SHA256SUMS` (« <empreinte>  <fichier> », « * » du mode binaire) → `[{ sha256, name }]`. */
export function parseSums(text) {
  const entries = [];
  for (const line of String(text ?? '').split('\n')) {
    const match = /^([0-9a-fA-F]{64})\s+\*?(.+)$/.exec(line.trim());
    if (match) entries.push({ sha256: match[1].toLowerCase(), name: match[2].trim() });
  }
  return entries;
}

/** Une chaîne prise LITTÉRALEMENT dans une expression régulière : tous ses métacaractères échappés. */
export const escapeRegExp = (value) => String(value ?? '').replace(/[.*+?^${}()|[\]\\]/g, '\\$&');

const ARCH_KEY = Object.freeze({ x86_64: 'x86_64', amd64: 'x86_64', x64: 'x86_64', aarch64: 'arm64', arm64: 'arm64' });

/**
 * La clé d'archive d'un fichier de la Release (contrat des paquets, 07/12) :
 *   Tentacle_TV-<v>-x86_64.AppImage → linux-x86_64-appimage   tentacle-tv_<v>_amd64.deb → linux-x86_64-deb
 *   tentacle-tv_<v>_x86_64.rpm      → linux-x86_64-rpm        tentacle-tv_<v>_x64.pkg.tar.zst → linux-x86_64-pacman
 * `null` : un fichier qui n'est pas un paquet, ou d'une autre version.
 */
export function assetKeyOf(name, version) {
  const v = escapeRegExp(version);
  const forms = [
    [new RegExp(`^Tentacle_TV-${v}-(x86_64|aarch64)\\.AppImage$`), 'appimage'],
    [new RegExp(`^tentacle-tv_${v}(?:-\\d+)?_(amd64|arm64)\\.deb$`), 'deb'],
    [new RegExp(`^tentacle-tv_${v}(?:-\\d+)?_(x86_64|aarch64)\\.rpm$`), 'rpm'],
    [new RegExp(`^tentacle-tv_${v}(?:-\\d+)?_(x64|x86_64|aarch64)\\.pkg\\.tar\\.zst$`), 'pacman'],
  ];
  for (const [re, format] of forms) {
    const match = re.exec(name ?? '');
    if (match) return `linux-${ARCH_KEY[match[1]]}-${format}`;
  }
  return null;
}

/**
 * Les archives du flux, d'après `SHA256SUMS` et ce que la Release ANNONCE (`gh release view
 * --json assets` : nom et taille). Refus : un fichier des sommes qui n'est pas un paquet de cette
 * version, deux fichiers pour une même clé, un fichier absent de la Release ou sans taille, et
 * une Release sans AppImage (le paquet qui se remplace lui-même : toujours produit).
 *
 * @param {object} p
 * @param {string} p.sums       le texte de `SHA256SUMS`
 * @param {{name: string, size: number}[]} p.listing  les assets de la Release
 * @param {string} p.repo       propriétaire/nom
 * @param {string} p.tag        desktop-vX.Y.Z
 * @param {string} p.version    X.Y.Z
 * @returns {{ assets: Record<string, {url: string, sha256: string, size: number, name: string}>, problems: string[] }}
 */
export function releaseAssets({ sums, listing, repo, tag, version }) {
  const problems = [];
  const assets = {};
  const listed = new Map((listing ?? []).map((asset) => [asset?.name, asset]));
  const entries = parseSums(sums);
  if (!entries.length) problems.push('SHA256SUMS vide ou illisible : aucune archive à publier');
  for (const { sha256, name } of entries) {
    const key = assetKeyOf(name, version);
    if (!key) {
      problems.push(`SHA256SUMS nomme « ${name} », qui n'est pas un paquet Linux de la version ${version}`);
      continue;
    }
    if (assets[key]) {
      problems.push(`deux fichiers pour l'archive « ${key} » : « ${assets[key].name} » et « ${name} »`);
      continue;
    }
    const online = listed.get(name);
    if (!online) {
      problems.push(`« ${name} » est dans SHA256SUMS mais pas dans la Release ${tag}`);
      continue;
    }
    if (!Number.isSafeInteger(online.size) || online.size <= 0) {
      problems.push(`« ${name} » : la Release ${tag} n'en annonce pas la taille`);
      continue;
    }
    assets[key] = { url: releaseAssetUrl(repo, tag, name), sha256, size: online.size, name };
  }
  if (entries.length && !Object.keys(assets).some((key) => key.endsWith('-appimage'))) {
    problems.push('aucune AppImage dans SHA256SUMS : le paquet qui se remplace lui-même manque');
  }
  return { assets, problems };
}

/**
 * Le paquet construit (`build-info.json`, dit par le binaire) lit-il CE flux ? Un paquet d'un autre
 * canal, ou au moteur éteint, ne recevrait jamais ce qu'on y publie.
 * @returns {string[]}
 */
export function builtForChannel({ info, channel, version }) {
  if (!info || typeof info !== 'object') return ['build-info.json illisible : le paquet ne dit pas ce qu\'il porte'];
  const problems = [];
  if (info.updateChannel !== channel) {
    problems.push(`le paquet de la Release lit le canal « ${info.updateChannel ?? '(moteur éteint)'} », pas « ${channel} » (TENTACLE_UPDATE_FEED, _PUBLIC_KEYS, _CHANNEL à la compilation)`);
  }
  if (typeof info.version === 'string' && info.version !== version) {
    problems.push(`le paquet de la Release porte la version ${info.version}, le flux annonce ${version}`);
  }
  return problems;
}

/** Une version juste au-dessous (pour jouer la règle de l'app d'un appareil en retard). */
export function versionBelow(version) {
  const [major, minor, patch] = version.split('.').map(Number);
  if (patch > 0) return `${major}.${minor}.${patch - 1}`;
  if (minor > 0) return `${major}.${minor - 1}.0`;
  return major > 0 ? `${major - 1}.0.0` : null;
}

/**
 * L'appareil dont on joue la règle avant publication, et ce qu'elle doit rendre : celui qui sert
 * le flux d'avant (sinon une version juste au-dessous) doit se voir PROPOSER cette version — ou
 * bloquer, sous un plancher reporté ; insister, avant une importante reportée.
 * @returns {{ current: string|null, expected: string }}
 */
export function readBackDevice({ decided, previous }) {
  const before = previous?.version;
  // Canal qui compte le build (bêta) : une re-livraison sous le même numéro se joue depuis le build d'avant.
  const rebuilt = before === decided.version && Number.isSafeInteger(decided.build) && Number.isSafeInteger(previous?.build)
    && previous.build < decided.build;
  if (rebuilt) return { current: before, currentBuild: previous.build, expected: 'propose' };
  const current = isVersion(before) && compareVersions(before, decided.version) < 0 ? before : versionBelow(decided.version);
  const below = (floor) => isVersion(floor) && current && compareVersions(current, floor) < 0;
  let expected = 'propose';
  if (decided.severity === 'critical' || below(decided.minVersion)) expected = 'block';
  else if (decided.severity === 'major' || below(decided.majorSince)) expected = 'insist';
  return { current, expected };
}

/**
 * Le verdict de la règle de l'app (`tentacle-update-verify --current … --platform-key …`) pour
 * chaque archive : l'appareil en retard doit recevoir CETTE version, par cette archive.
 * @param {Record<string, object>} readBacks  clé d'archive → sortie JSON du binaire
 * @returns {string[]}
 */
export function verdictProblems({ decided, plan, readBacks }) {
  const problems = [];
  // Le nom que l'app donne à cette sortie : la version, et son build là où il compte (« 1.52.0+1549000 »).
  const wanted = releaseLabel(decided);
  for (const key of Object.keys(decided.assets ?? {})) {
    const verdict = readBacks?.[key]?.verdict;
    if (!verdict) {
      problems.push(`archive « ${key} » : la règle de l'app n'a pas été jouée`);
      continue;
    }
    if (verdict.prompt !== plan.expected || verdict.release !== wanted) {
      problems.push(`archive « ${key} » : un appareil en ${plan.current} ne prendrait pas ${wanted} — la règle rend « ${verdict.prompt ?? ''} » pour « ${verdict.release ?? ''} », « ${plan.expected} » était attendu`);
    }
  }
  return problems;
}

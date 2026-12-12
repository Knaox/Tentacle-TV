// Le FLUX DE MISE À JOUR du bureau Rust — la DÉCISION de ce qui se publie.
//
// Le bureau Rust lit un flux signé (ed25519), À PART de `updates/store-versions.json`
// (que l'ancien bureau Electron lit, et qu'on ne touche pas). Chaque mise à jour y dit
// son NIVEAU — normale, importante, obligatoire — et, s'il y en a un, le PLANCHER sous
// lequel elle devient obligatoire. Une erreur ici bloque ou ne bloque pas des appareils :
// rien ne se devine, tout ce qui est douteux est un REFUS (demande de Damien du
// 2026-11-14 : « comme actuellement, mais fiable »).
//
//   level           normal (défaut) · important · mandatory   — entrée du workflow
//   mandatory_below X.Y.Z, ou vide : plancher inchangé          — entrée du workflow
//
// Le canal de DÉVELOPPEMENT (`dev`, cran dev de desktop.yml) : un paquet de dev ne change pas
// de version, son NUMÉRO DE BUILD monte — l'app y lit « même version, build supérieur » comme
// une mise à jour normale (`tentacle-core` `app_update/release.rs`). Sur ce canal seulement :
// build STRICTEMENT croissant, version inchangée permise, aucun plancher de version, niveau normal
// ou mandatory (L-15) : un build obligatoire pose le PLANCHER DES BUILDS (`minBuild`, TestFlight
// dans son entrée), qu'une livraison normale REPORTE (une app d'avant L-15 l'ignore : une normale).
// Le canal `beta` (cran test) compte AUSSI le build (12/12, Damien : « beta et dev = pareil ») : une
// re-livraison sous le même numéro y est une mise à jour. Le build y est exigé et écrit, jamais en
// recul à version égale ; le reste (niveau, plancher de version) reste celui d'une livraison. Sur
// `stable`, le build n'est ni exigé ni écrit.
//
// Refusés, jamais publiés : un niveau absent ou inconnu ; un plancher au-dessus de la
// version ; un plancher qui BAISSE sans demande explicite ; un `issuedAt` qui recule ;
// une version qui recule ; une archive manquante (ou mal formée) pour une cible livrée ;
// une obligatoire sans sa raison dans les deux langues.
//
// Pur, zéro dépendance, testé hors ligne (test/desktop-feed.test.mjs). La signature et
// la relecture par le code de l'app : `desktop-feed-sign.mjs`.
import { compareVersions, isVersion } from './versions.mjs';

/** Le niveau demandé → le mot du manifeste (ceux que l'app lit, figés). */
export const SEVERITY_OF = Object.freeze({ normal: 'minor', important: 'major', mandatory: 'critical' });
const LEVEL_OF = Object.freeze({ minor: 'normal', major: 'important', critical: 'mandatory' });
const RANK = Object.freeze({ normal: 0, important: 1, mandatory: 2 });

/** Les clés d'archive que l'app sait lire (une par appareil qui se remplace ou s'installe à la main). */
export const ASSET_KEYS = Object.freeze([
  'macos-arm64', 'macos-x86_64',
  'linux-x86_64-appimage', 'linux-arm64-appimage',
  'linux-x86_64-deb', 'linux-x86_64-rpm', 'linux-x86_64-pacman',
  'windows-x86_64-zip', 'windows-arm64-zip',
]);
/** Les boutiques : leur entrée n'entre au flux que lorsqu'elles SERVENT la version. `testflight` :
 * canal `dev` seulement, avec SON build (K-13) — écrite une fois le build traité et distribué. */
export const STORE_KEYS = Object.freeze(['mac-app-store', 'microsoft-store', 'testflight']);

/** Le canal de développement (le mot que l'app compile : TENTACLE_UPDATE_CHANNEL). */
export const DEV_CHANNEL = 'dev';
/** Les canaux où le numéro de build compte — ceux de `tentacle-core` `app_update/release.rs`. */
export const BUILD_CHANNELS = Object.freeze([DEV_CHANNEL, 'beta']);
const isBuild = (value) => Number.isSafeInteger(value) && value > 0;
/** Le numéro de build compte-t-il sur ce canal ? */
export const buildsCount = (channel) => BUILD_CHANNELS.includes(text(channel));
/** Le NOM d'une sortie, comme l'app le dit (`release_label`) : « 1.52.0+1549000 » là où le build compte. */
export const releaseLabel = (manifest) => (isBuild(manifest?.build) ? `${manifest.version}+${manifest.build}` : manifest?.version);

const SHA256_RE = /^[0-9a-f]{64}$/;
const isHttps = (url) => typeof url === 'string' && /^https:\/\/[^/@\s]+\/\S*$/.test(url);
const isStoreUrl = (url) => isHttps(url) || (typeof url === 'string' && /^(macappstore|ms-windows-store):\/\/\S+$/.test(url));
const text = (value) => (typeof value === 'string' ? value.trim() : '');

/** Le niveau d'un manifeste déjà publié (« normal » pour un mot inconnu, comme l'app). */
export const levelOfManifest = (manifest) => LEVEL_OF[manifest?.severity] ?? 'normal';

function assetProblems(key, asset) {
  const problems = [];
  if (!ASSET_KEYS.includes(key)) problems.push(`archive « ${key} » : clé inconnue de l'app`);
  if (!asset || typeof asset !== 'object') return [...problems, `archive « ${key} » : absente`];
  if (!isHttps(asset.url)) problems.push(`archive « ${key} » : adresse non https`);
  if (!SHA256_RE.test(asset.sha256 ?? '')) problems.push(`archive « ${key} » : empreinte SHA-256 absente ou mal formée`);
  if (!Number.isSafeInteger(asset.size) || asset.size <= 0) problems.push(`archive « ${key} » : taille absente`);
  return problems;
}

function storeProblems(key, entry, version) {
  const problems = [];
  if (!STORE_KEYS.includes(key)) problems.push(`boutique « ${key} » : inconnue de l'app`);
  if (!isVersion(entry?.version)) return [...problems, `boutique « ${key} » : version servie absente`];
  if (!isStoreUrl(entry.url)) problems.push(`boutique « ${key} » : adresse de la fiche absente ou refusée`);
  if (entry.build !== undefined && !isBuild(entry.build)) problems.push(`boutique « ${key} » : build « ${entry.build} » mal formé`);
  if (key === 'testflight' && !isBuild(entry.build)) problems.push('boutique « testflight » : le build servi manque (canal dev)');
  const floor = entry.minBuild;
  if (floor !== undefined && !(isBuild(floor) && isBuild(entry.build) && floor <= entry.build)) problems.push(`boutique « ${key} » : plancher des builds « ${floor} » mal formé ou au-dessus du build servi (${entry.build}) : bloqués sans remède`);
  if (compareVersions(entry.version, version) > 0) {
    problems.push(`boutique « ${key} » : sert ${entry.version}, plus récente que le flux (${version})`);
  }
  return problems;
}

/** Ce qui vaut pour toute écriture du flux : niveau, plancher, date, raison. */
function commonProblems({ level, mandatoryBelow, allowLowerFloor, version, previous, now, reason }) {
  const problems = [];
  if (!Object.hasOwn(SEVERITY_OF, level ?? '')) {
    problems.push(`niveau « ${level ?? ''} » absent ou inconnu (attendu : normal, important, mandatory)`);
  }
  const floor = text(mandatoryBelow);
  const before = isVersion(previous?.minVersion) ? previous.minVersion : null;
  if (floor && !isVersion(floor)) problems.push(`plancher « ${floor} » : pas une version X.Y.Z`);
  if (isVersion(floor) && isVersion(version) && compareVersions(floor, version) > 0) {
    problems.push(`plancher ${floor} au-dessus de la version livrée ${version} : tous les appareils seraient bloqués sans remède`);
  }
  if (isVersion(floor) && before && compareVersions(floor, before) < 0 && !allowLowerFloor) {
    problems.push(`plancher ${floor} plus bas que celui en service (${before}) : à demander explicitement`);
  }
  if (!Number.isSafeInteger(now) || now <= 0) problems.push('date d\'émission absente');
  else if (Number.isSafeInteger(previous?.issuedAt) && now <= previous.issuedAt) {
    problems.push(`issuedAt ${now} ne dépasse pas celui en service (${previous.issuedAt}) : les appareils refuseraient le flux`);
  }
  // Obligatoire (par le niveau ou par un plancher relevé) : l'écran plein dit POURQUOI.
  const raised = isVersion(floor) && (!before || compareVersions(floor, before) > 0);
  if ((level === 'mandatory' || raised) && (!text(reason?.fr) || !text(reason?.en))) {
    problems.push('mise à jour obligatoire sans sa raison en français ET en anglais (bloc « ### Sécurité » / « ### Security »)');
  }
  return problems;
}

/** Ce que le canal bêta exige en plus : un build, qui ne recule pas à version égale (une relance garde le sien). */
function betaBuildProblems({ build, version, previous }) {
  if (!isBuild(build)) return [`canal beta : numéro de build « ${build ?? ''} » absent ou mal formé (un entier positif)`];
  if (previous?.version === version && isBuild(previous?.build) && build < previous.build) {
    return [`canal beta : le build ${build} recule sous celui en service (${previous.build}) pour la même version ${version}`];
  }
  return [];
}

/** Ce que le canal de développement exige en plus : un build qui monte (ou sa relance vérifiée), ni plancher de version. */
function devProblems({ build, level, mandatoryBelow, previous, completes }) {
  const problems = [];
  if (!isBuild(build)) problems.push(`canal dev : numéro de build « ${build ?? ''} » absent ou mal formé (un entier positif)`);
  else if (isBuild(previous?.build) && (build < previous.build || (build === previous.build && completes !== true))) {
    problems.push(`canal dev : le build ${build} ne dépasse pas celui en service (${previous.build}) : aucune app ne le prendrait`);
  }
  // « Important » ne parle que d'une version ; un build est obligatoire par le plancher des builds.
  if (level === 'important') problems.push('canal dev : niveau « important » refusé (un build est normal ou obligatoire : normal, mandatory)');
  if (text(mandatoryBelow) || isVersion(previous?.minVersion)) problems.push('canal dev : aucun plancher de version (un build obligatoire pose le plancher des builds)');
  if (previous?.minBuild !== undefined && !isBuild(previous.minBuild)) problems.push(`canal dev : plancher des builds en service « ${previous.minBuild} » mal formé`);
  return problems;
}

/**
 * Le manifeste d'une LIVRAISON.
 *
 * @param {object} p
 * @param {string} p.version         la version livrée (X.Y.Z)
 * @param {string} p.channel         « stable », « beta », ou « dev » (le build y compte)
 * @param {number} [p.build]         le numéro de build du paquet — canal dev : obligatoire, strictement croissant
 *                                   (sauf `completes` : la relance du build en service, déjà vérifiée)
 * @param {string} p.level           normal · important · mandatory
 * @param {string} [p.mandatoryBelow] plancher demandé ; vide : inchangé
 * @param {boolean} [p.allowLowerFloor] baisser le plancher, demandé explicitement
 * @param {object|null} p.previous   le manifeste en service (relu du flux publié), ou null
 * @param {string[]} p.targets       les clés d'archive des cibles livrées par ce run
 * @param {Record<string, {url: string, sha256: string, size: number}>} p.assets
 * @param {Record<string, {version: string, url: string, build?: number}>} [p.stores]
 *                                   ce que ce run fait SERVIR (TestFlight au cran dev, une fois distribué)
 * @param {{fr: string, en: string}} p.notes
 * @param {{fr: string, en: string}} [p.reason]
 * @param {string} [p.notesUrl]
 * @param {string} [p.downloadUrl]
 * @param {number} p.now             secondes Unix
 * @returns {{problems: string[], manifest: object|null}}
 */
export function deliveryManifest(p) {
  const problems = [];
  const { version, previous } = p;
  if (!isVersion(version)) problems.push(`version « ${version ?? ''} » : pas une version X.Y.Z`);
  if (!text(p.channel)) problems.push('canal absent');
  if (previous && text(previous.channel) !== text(p.channel)) {
    problems.push(`le flux en service est du canal « ${previous.channel} », pas « ${p.channel} »`);
  }
  if (isVersion(version) && isVersion(previous?.version) && compareVersions(version, previous.version) < 0) {
    problems.push(`le flux sert déjà ${previous.version}, plus récente que ${version}`);
  }
  problems.push(...commonProblems(p));
  const dev = text(p.channel) === DEV_CHANNEL;
  const builds = buildsCount(p.channel);
  if (dev) problems.push(...devProblems(p));
  else if (builds) problems.push(...betaBuildProblems(p));
  if (!p.targets?.length) problems.push('aucune cible livrée');
  for (const key of p.targets ?? []) {
    if (!p.assets?.[key]) problems.push(`archive manquante pour la cible livrée « ${key} »`);
  }
  for (const [key, asset] of Object.entries(p.assets ?? {})) problems.push(...assetProblems(key, asset));
  if (problems.length) return { problems, manifest: null };

  const floor = text(p.mandatoryBelow) || (isVersion(previous?.minVersion) ? previous.minVersion : '');
  const minBuild = dev && (p.level === 'mandatory' ? p.build : (isBuild(previous?.minBuild) ? previous.minBuild : 0)); // plancher des builds
  // La dernière importante jusqu'à cette version comprise : celle-ci, sinon celle d'avant.
  const since = p.level === 'important' ? version : (isVersion(previous?.majorSince) ? previous.majorSince : '');
  // Une boutique garde son entrée d'une livraison à l'autre : elle dit ce qu'elle SERT, pas ce qu'on livre.
  // Celles que ce run sert lui-même (`p.stores`, TestFlight au cran dev) remplacent les leurs.
  for (const [key, entry] of Object.entries(p.stores ?? {})) problems.push(...storeProblems(key, entry, version));
  if (problems.length) return { problems, manifest: null };
  const stores = Object.fromEntries(Object.entries({ ...previous?.stores, ...p.stores })
    .filter(([key, entry]) => storeProblems(key, entry, version).length === 0));
  const manifest = {
    version, ...(builds ? { build: p.build } : {}),
    channel: text(p.channel), severity: SEVERITY_OF[p.level], issuedAt: p.now,
    ...(floor ? { minVersion: floor } : {}),
    ...(minBuild ? { minBuild } : {}),
    ...(since ? { majorSince: since } : {}),
    notes: { fr: text(p.notes?.fr), en: text(p.notes?.en) },
    ...(text(p.reason?.fr) ? { reason: { fr: text(p.reason.fr), en: text(p.reason.en) } } : {}),
    ...(isHttps(p.notesUrl) ? { notesUrl: p.notesUrl } : {}),
    ...(isHttps(p.downloadUrl) ? { downloadUrl: p.downloadUrl } : {}),
    assets: Object.fromEntries(Object.keys(p.assets).sort().map((key) => [key, {
      url: p.assets[key].url, sha256: p.assets[key].sha256, size: p.assets[key].size,
    }])),
    ...(Object.keys(stores).length ? { stores } : {}),
  };
  return { problems: [], manifest };
}

/**
 * Le geste « FLUX SEUL » : relever le niveau ou le plancher d'une version DÉJÀ livrée,
 * sans rien reconstruire (une faille découverte après coup). Archives et notes inchangées.
 *
 * @param {object} p
 * @param {object|null} p.previous  le manifeste en service
 * @param {string} p.level          le niveau voulu
 * @param {string} [p.mandatoryBelow]
 * @param {boolean} [p.allowLowerFloor]
 * @param {boolean} [p.allowLowerLevel] baisser le niveau, demandé explicitement
 * @param {{fr: string, en: string}} [p.reason]
 * @param {number} p.now
 */
export function feedOnlyManifest(p) {
  const { previous } = p;
  if (!previous || !isVersion(previous.version)) {
    return { problems: ['aucun flux en service : rien à relever (une livraison d\'abord)'], manifest: null };
  }
  const reason = text(p.reason?.fr) ? p.reason : previous.reason;
  const problems = commonProblems({ ...p, reason, version: previous.version });
  const before = levelOfManifest(previous);
  if (Object.hasOwn(RANK, p.level ?? '') && RANK[p.level] < RANK[before] && !p.allowLowerLevel) {
    problems.push(`niveau ${p.level} plus bas que celui en service (${before}) : à demander explicitement`);
  }
  if (problems.length) return { problems, manifest: null };
  const floor = text(p.mandatoryBelow) || previous.minVersion || '';
  const { severity: _severity, minVersion: _floor, issuedAt: _issued, reason: _reason, majorSince, ...kept } = previous;
  const since = p.level === 'important' ? previous.version : majorSince;
  const manifest = {
    ...kept, severity: SEVERITY_OF[p.level], issuedAt: p.now,
    ...(floor ? { minVersion: floor } : {}),
    ...(since ? { majorSince: since } : {}),
    ...(text(reason?.fr) ? { reason: { fr: text(reason.fr), en: text(reason.en) } } : {}),
  };
  return { problems: [], manifest };
}

/**
 * Une BOUTIQUE sert maintenant telle version (constaté par le veilleur) : son entrée
 * entre au flux — c'est elle qui permet à une obligatoire de bloquer les apps de cette
 * boutique. Jamais à l'envoi, qui précède l'examen de plusieurs heures.
 */
export function storeServingManifest({ previous, store, version, url, now }) {
  if (!previous || !isVersion(previous.version)) return { problems: ['aucun flux en service'], manifest: null };
  const problems = storeProblems(store, { version, url }, previous.version);
  const served = previous.stores?.[store]?.version;
  if (isVersion(served) && isVersion(version) && compareVersions(version, served) < 0) {
    problems.push(`boutique « ${store} » : ${version} serait un recul (elle sert ${served})`);
  }
  if (!Number.isSafeInteger(now) || now <= (previous.issuedAt ?? 0)) problems.push('issuedAt ne dépasse pas celui en service');
  if (problems.length) return { problems, manifest: null };
  return { problems: [], manifest: { ...previous, issuedAt: now, stores: { ...previous.stores, [store]: { version, url } } } };
}

/**
 * Le CONTRÔLE AVANT PUBLICATION : le flux signé, RELU par le code de l'app
 * (`tentacle-update-verify`, qui rend ce qu'un appareil comprend), comparé à la décision ;
 * et chaque archive RETÉLÉCHARGÉE, son empreinte et sa taille comparées.
 *
 * @param {object} p
 * @param {object} p.decided   le manifeste décidé (`deliveryManifest` / `feedOnlyManifest`)
 * @param {object} p.readBack  la sortie JSON de `tentacle-update-verify`
 * @param {Record<string, {sha256: string, size: number}>} p.downloads ce qui a été retéléchargé
 * @returns {string[]} les problèmes ; vide = publiable
 */
export function reviewProblems({ decided, readBack, downloads }) {
  if (!readBack?.ok) return [`le code de l'app refuse le flux signé : ${readBack?.code ?? 'illisible'}`];
  const problems = [];
  const read = readBack.manifest ?? {};
  const same = (name, got, want) => {
    if ((got ?? '') !== (want ?? '')) problems.push(`${name} : l'app lit « ${got ?? ''} », la décision était « ${want ?? ''} »`);
  };
  same('version', read.version, decided.version);
  same('build', read.build || 0, decided.build || 0);
  same('canal', read.channel, decided.channel);
  same('niveau', read.level, levelOfManifest(decided));
  same('plancher', read.minVersion, decided.minVersion);
  same('plancher des builds', read.minBuild || 0, decided.minBuild || 0);
  same('dernière importante', read.majorSince, decided.majorSince);
  same('issuedAt', read.issuedAt, decided.issuedAt);
  same('raison (fr)', read.reason?.fr, decided.reason?.fr);
  same('raison (en)', read.reason?.en, decided.reason?.en);
  const keys = (object) => Object.keys(object ?? {}).sort().join(', ');
  same('archives', keys(read.assets), keys(decided.assets));
  same('boutiques', keys(read.stores), keys(decided.stores));
  for (const [key, asset] of Object.entries(decided.assets ?? {})) {
    const seen = read.assets?.[key];
    if (seen && (seen.url !== asset.url || seen.sha256 !== asset.sha256 || seen.size !== asset.size)) {
      problems.push(`archive « ${key} » : l'app ne lit pas ce qui a été décidé`);
    }
    const fetched = downloads?.[key];
    if (!fetched) problems.push(`archive « ${key} » : pas retéléchargée avant publication`);
    else if (fetched.sha256 !== asset.sha256 || fetched.size !== asset.size) {
      problems.push(`archive « ${key} » : ce qui est en ligne (${fetched.size} octets) n'a pas l'empreinte signée`);
    }
  }
  for (const [key, entry] of Object.entries(decided.stores ?? {})) {
    const seen = read.stores?.[key];
    if (seen && (seen.version !== entry.version || seen.url !== entry.url || (seen.build || 0) !== (entry.build || 0)
      || (seen.minBuild || 0) !== (entry.minBuild || 0))) {
      problems.push(`boutique « ${key} » : l'app ne lit pas ce qui a été décidé`);
    }
  }
  return problems;
}

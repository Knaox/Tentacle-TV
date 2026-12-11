// Le CRAN DEV du bureau (desktop.yml, `channel: dev`) — où vit ce qu'il publie, et ce qu'il
// vérifie avant de construire. Pur, zéro dépendance, testé hors ligne
// (test/desktop-feed-dev.test.mjs). La décision du manifeste reste `desktop-feed.mjs`.
//
// OÙ. Une seule Release ROULANTE, `desktop-dev`, en pré-version, jamais « latest » :
//
//   desktop-dev/dev.json                                   le flux signé (remplacé EN DERNIER)
//   desktop-dev/Tentacle_TV-1.50.0-b1538123-x86_64.AppImage  un paquet par build (les 3 derniers)
//
// Pourquoi pas un fichier poussé sur `main` (comme `updates/desktop/stable.json` le sera) : un
// paquet de dev part de la branche `dev`, plusieurs fois par jour — un commit de la CI sur `main`
// à chaque fois salirait son histoire, demanderait le droit d'y pousser depuis `dev`, et le cache
// de raw.githubusercontent.com (5 min) retarderait l'essai. Un asset de Release a une adresse
// STABLE (compilée dans l'app : TENTACLE_UPDATE_FEED), se remplace sans commit ni tag de plus, et
// ne touche ni `main`, ni `stable`, ni `beta`, ni `updates/store-versions.json`.
import { DEV_CHANNEL, SEVERITY_OF, deliveryManifest, levelOfManifest } from './desktop-feed.mjs';
import { publicKeyOf } from './desktop-feed-sign.mjs';
import { compareVersions, isVersion } from './versions.mjs';

/** Le tag de la Release roulante (ne correspond PAS au déclencheur `desktop-v*`). */
export const DEV_RELEASE_TAG = 'desktop-dev';
/** Le nom du flux dans cette Release. */
export const DEV_FEED_ASSET = `${DEV_CHANNEL}.json`;
/** Combien de builds restent téléchargeables (une app en plein téléchargement ne perd pas son archive). */
export const DEV_KEPT_BUILDS = 3;

const REPO_RE = /^[\w.-]+\/[\w.-]+$/;
const ARCH_OF = Object.freeze({ 'linux-x86_64-appimage': 'x86_64', 'linux-arm64-appimage': 'aarch64' });
const ASSET_RE = /^Tentacle_TV-(\d+\.\d+\.\d+)-b(\d+)-(x86_64|aarch64)\.AppImage$/;

function releaseUrl(repo, name) {
  if (!REPO_RE.test(repo ?? '')) throw new Error(`dépôt illisible : « ${repo ?? ''} » (attendu : propriétaire/nom)`);
  return `https://github.com/${repo}/releases/download/${DEV_RELEASE_TAG}/${name}`;
}

/** L'adresse du flux dev — COMPILÉE dans chaque paquet de dev (`TENTACLE_UPDATE_FEED`). */
export const devFeedUrl = (repo) => releaseUrl(repo, DEV_FEED_ASSET);

/** Le nom de l'archive d'un build (unique par build : une Release ne garde qu'un asset par nom). */
export function devAssetName({ version, build, key }) {
  const arch = ARCH_OF[key];
  if (!arch) throw new Error(`cible « ${key} » : le cran dev ne publie que des AppImage (${Object.keys(ARCH_OF).join(', ')})`);
  if (!/^\d+\.\d+\.\d+$/.test(version ?? '')) throw new Error(`version illisible : « ${version ?? ''} »`);
  if (!Number.isSafeInteger(build) || build <= 0) throw new Error(`build illisible : « ${build ?? ''} »`);
  return `Tentacle_TV-${version}-b${build}-${arch}.AppImage`;
}

export const devAssetUrl = (repo, name) => releaseUrl(repo, name);

/**
 * Les anciens paquets à retirer de la Release : tout build au-delà des `keep` plus récents.
 * Le flux, les fichiers d'un autre nom et le build qu'on vient de poser ne partent jamais.
 * @param {string[]} names  les assets de la Release
 * @param {number} current  le build publié par ce run
 */
export function prunableAssets(names, current, keep = DEV_KEPT_BUILDS) {
  const builds = [...new Set(names.map((name) => Number(ASSET_RE.exec(name)?.[2])).filter(Number.isSafeInteger))];
  const kept = new Set([...builds].sort((a, b) => b - a).slice(0, keep).concat(current));
  return names.filter((name) => {
    const build = Number(ASSET_RE.exec(name)?.[2]);
    return Number.isSafeInteger(build) && !kept.has(build);
  });
}

/** `id:base64[,id:base64]` (la variable publique `TENTACLE_UPDATE_PUBLIC_KEYS`) → `{ id: base64 }`. */
export function parsePublicKeys(text) {
  const keys = {};
  for (const part of String(text ?? '').split(',').map((entry) => entry.trim()).filter(Boolean)) {
    const at = part.indexOf(':');
    const [id, key] = [part.slice(0, at), part.slice(at + 1)];
    // 32 octets en base64 : 44 caractères, un « = » de bourrage.
    if (at > 0 && /^[A-Za-z0-9+/]{43}=$/.test(key)) keys[id] = key;
  }
  return keys;
}

/**
 * QUELLE clé signera : celle des clés COMPILÉES dans les apps dont le secret est la moitié privée.
 * Aucune : chaque appareil refuserait le flux (`unknown_key`, `bad_signature`), et le run ne s'en
 * apercevrait qu'à la fin. L'identifiant se DÉDUIT (pas de variable de plus à tenir) : à une
 * rotation, on remplace le secret, et la clé publique correspondante est déjà dans la liste.
 * @returns {{ keyId: string|null, problems: string[] }}
 */
export function signingKey({ privatePem, publicKeys }) {
  const keys = parsePublicKeys(publicKeys);
  const refused = (problem) => ({ keyId: null, problems: [problem] });
  if (!Object.keys(keys).length) {
    return refused('aucune clé publique : pose la variable du dépôt TENTACLE_UPDATE_PUBLIC_KEYS (« id:base64[,id:base64] »)');
  }
  if (!String(privatePem ?? '').trim()) return refused('clé de signature absente : pose le secret TENTACLE_UPDATE_SIGNING_KEY (PEM PKCS#8 ed25519)');
  let derived;
  try {
    derived = publicKeyOf(privatePem);
  } catch {
    return refused('clé de signature illisible : un PEM PKCS#8 ed25519 est attendu (secret TENTACLE_UPDATE_SIGNING_KEY)');
  }
  const keyId = Object.keys(keys).find((id) => keys[id] === derived);
  return keyId
    ? { keyId, problems: [] }
    : refused(`le secret TENTACLE_UPDATE_SIGNING_KEY n'est la moitié privée d'aucune clé compilée dans les apps (${Object.keys(keys).join(', ')}) : elles refuseraient le flux`);
}

/** Les notes d'un paquet de dev : d'où il vient, rien d'autre (pas un changelog). */
export function devNotes({ version, build, sha, ref }) {
  const short = String(sha ?? '').slice(0, 8);
  const from = ref ? ` (${ref})` : '';
  return {
    fr: `Paquet de développement ${version}, build ${build} — commit ${short}${from}.`,
    en: `Development package ${version}, build ${build} — commit ${short}${from}.`,
  };
}

/**
 * Ce que le paquet construit DIT de lui (`build-info.json`, écrit d'après `tentacle-gpui
 * --build-info`) face à ce que le run va publier : un paquet d'un autre build, d'un autre canal
 * ou sans moteur de mise à jour ne se publie pas sur le flux dev (il ne se mettrait jamais à jour,
 * ou reprendrait son propre build en boucle).
 * @returns {string[]}
 */
export function builtPackageProblems({ info, build }) {
  if (!info || typeof info !== 'object') return ['build-info.json illisible : le paquet ne dit pas ce qu\'il porte'];
  const problems = [];
  if (info.build !== build) problems.push(`le paquet porte le build ${info.build ?? '(aucun)'}, le run publie ${build} (TENTACLE_PACKAGE_BUILD à la compilation)`);
  if (info.updateChannel !== DEV_CHANNEL) {
    problems.push(`le paquet lit le canal « ${info.updateChannel ?? '(moteur éteint)'} », pas « ${DEV_CHANNEL} » (TENTACLE_UPDATE_FEED, _PUBLIC_KEYS, _CHANNEL à la compilation)`);
  }
  return problems;
}

/**
 * POURQUOI un build obligatoire bloque (l'écran plein de l'app, signé avec le flux) : le cran dev
 * n'a pas de changelog — un texte fixe, dans les deux langues, au vouvoiement de l'app.
 */
export const DEV_MANDATORY_REASON = Object.freeze({
  fr: 'Ce build de développement remplace les précédents : installez-le pour continuer à utiliser Tentacle.',
  en: 'This development build replaces the previous ones: install it to keep using Tentacle.',
});

/** L'entrée TestFlight du flux dev. Son adresse n'est qu'un repère (https, lisible par l'app) :
 * l'app ouvre TestFlight à une adresse FIGÉE (`tentacle-core` `store_origin.rs`), jamais celle-ci. */
export const TESTFLIGHT_STORE = 'testflight';
export const TESTFLIGHT_STORE_URL = 'https://beta.itunes.apple.com/v1/app/6760205634';

const isBuild = (value) => Number.isSafeInteger(value) && value > 0;

/**
 * La RELANCE du build en service (« Re-run failed jobs » : macOS reparti après que Linux a publié
 * seul) COMPLÈTE le flux, sans rien y refaire : même version, même niveau, chaque archive en
 * service reprise à l'IDENTIQUE (adresse, empreinte, taille), et quelque chose EN PLUS — l'entrée
 * TestFlight, ou l'archive d'une autre cible. Une relance qui n'ajoute rien, ou qui retire ou
 * change une archive qu'un appareil a peut-être déjà téléchargée et vérifiée, est refusée.
 * @returns {string[]} vide : la relance complète le flux en service
 */
export function completionProblems({ previous, version, build, level, assets, testflight }) {
  const served = `canal dev : le build ${build} est déjà en service`;
  const problems = [];
  if (previous.version !== version) problems.push(`${served} en ${previous.version} : une relance ne le livre pas en ${version}`);
  const before = levelOfManifest(previous);
  if (before !== level) problems.push(`${served} au niveau ${before} : une relance ne le passe pas en ${level}`);
  for (const [key, asset] of Object.entries(previous.assets ?? {})) {
    const again = assets?.[key];
    if (!again) problems.push(`${served} avec l'archive « ${key} » : une relance ne la retire pas`);
    else if (again.url !== asset.url || again.sha256 !== asset.sha256 || again.size !== asset.size) {
      problems.push(`${served} avec une autre archive « ${key} » (adresse, empreinte ou taille) : une relance ne la change pas`);
    }
  }
  const added = testflight === true || Object.keys(assets ?? {}).some((key) => !previous.assets?.[key]);
  if (!problems.length && !added) {
    problems.push(`canal dev : le build ${build} ne dépasse pas celui en service (${previous.build}) et ne lui ajoute rien (ni archive, ni build TestFlight) : aucune app n'y verrait de changement`);
  }
  return problems;
}

/**
 * Le flux dev d'UN run (K-15) : l'AppImage de Linux et/ou le build TestFlight de macOS — chacun
 * n'y entre que s'il est PRÊT (archive posée ; build traité ET distribué). Ce qui n'est pas livré
 * par ce run garde son entrée d'avant : un run macOS seul ne touche ni l'archive, ni le build de
 * Linux (une AppImage verrait sinon « build supérieur » et reposerait la même archive). La relance
 * du build en service ne fait que COMPLÉTER le flux (`completionProblems`).
 *
 * @param {object} p
 * @param {object|null} p.previous  le manifeste en service, ou null
 * @param {string} p.version        versions.json → desktop
 * @param {number} p.build          le build de CE run
 * @param {Record<string, {url: string, sha256: string, size: number}>|null} p.assets  Linux, s'il est livré
 * @param {boolean} p.testflight    macOS livré : le build est traité et distribué sur TestFlight
 * @param {boolean} [p.mandatory]   L-15 : ce build est OBLIGATOIRE — il devient le plancher des
 *                                  builds de ce qu'il livre (archives, entrée TestFlight)
 * @param {{fr: string, en: string}} p.notes
 * @param {string} [p.downloadUrl]
 * @param {number} p.now
 * @returns {{problems: string[], manifest: object|null}}
 */
export function devFeedManifest(p) {
  const { previous, version, build } = p;
  const served = previous?.stores?.[TESTFLIGHT_STORE]?.build;
  const mandatory = p.mandatory === true;
  // Le plancher de TestFlight suit son entrée : ce build s'il est obligatoire, sinon celui en service.
  const before = previous?.stores?.[TESTFLIGHT_STORE]?.minBuild;
  const floor = mandatory ? build : (isBuild(before) ? before : 0);
  const stores = p.testflight
    ? { [TESTFLIGHT_STORE]: { version, build, ...(floor ? { minBuild: floor } : {}), url: TESTFLIGHT_STORE_URL } }
    : {};
  // Un plancher en service ou posé par ce run : l'écran plein dit pourquoi.
  const floors = mandatory || isBuild(previous?.minBuild) || isBuild(before);
  const reason = floors ? DEV_MANDATORY_REASON : undefined;
  const problems = [];
  if (!p.assets && !p.testflight) problems.push('canal dev : ni AppImage ni build TestFlight à publier');
  if (p.testflight && isBuild(served) && isBuild(build) && build <= served) {
    problems.push(`canal dev : le build TestFlight ${build} ne dépasse pas celui en service (${served}) : aucune app ne le prendrait`);
  }
  const level = mandatory ? 'mandatory' : 'normal';
  // Le build en service, relancé : il complète le flux (`completionProblems`), jamais il ne le refait.
  const completes = Boolean(p.assets) && isBuild(build) && previous?.build === build;
  if (completes) problems.push(...completionProblems({ previous, version, build, level, assets: p.assets, testflight: p.testflight }));
  if (problems.length) return { problems, manifest: null };
  if (p.assets) {
    return deliveryManifest({
      version, build, channel: DEV_CHANNEL, level, previous, stores, reason, completes,
      targets: Object.keys(p.assets), assets: p.assets, notes: p.notes, downloadUrl: p.downloadUrl, now: p.now,
    });
  }
  // macOS seul : la seule entrée TestFlight change ; le reste du flux est repris tel quel.
  if (!isVersion(version)) problems.push(`version « ${version ?? ''} » : pas une version X.Y.Z`);
  if (!isBuild(build)) problems.push(`canal dev : numéro de build « ${build ?? ''} » absent ou mal formé (un entier positif)`);
  if (previous && previous.channel !== DEV_CHANNEL) problems.push(`le flux en service est du canal « ${previous.channel} », pas « ${DEV_CHANNEL} »`);
  if (Number.isSafeInteger(previous?.issuedAt) && p.now <= previous.issuedAt) {
    problems.push(`issuedAt ${p.now} ne dépasse pas celui en service (${previous.issuedAt}) : les appareils refuseraient le flux`);
  }
  if (isVersion(version) && isVersion(previous?.stores?.[TESTFLIGHT_STORE]?.version)
    && compareVersions(version, previous.stores[TESTFLIGHT_STORE].version) < 0) {
    problems.push(`TestFlight sert déjà ${previous.stores[TESTFLIGHT_STORE].version}, plus récente que ${version}`);
  }
  if (problems.length) return { problems, manifest: null };
  const { reason: _reason, ...base } = previous ?? {
    version, channel: DEV_CHANNEL, notes: p.notes, ...(p.downloadUrl ? { downloadUrl: p.downloadUrl } : {}), assets: {},
  };
  const severity = SEVERITY_OF[mandatory ? 'mandatory' : 'normal'];
  return {
    problems: [],
    manifest: { ...base, severity, issuedAt: p.now, ...(reason ? { reason } : {}), stores: { ...base.stores, ...stores } },
  };
}

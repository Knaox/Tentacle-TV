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
import { DEV_CHANNEL } from './desktop-feed.mjs';
import { publicKeyOf } from './desktop-feed-sign.mjs';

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

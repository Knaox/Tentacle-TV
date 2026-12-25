// L'OBLIGATOIRE d'une livraison du bureau, et le PLANCHER des boutiques (06/12, axe `win-maj` ; Mac et Linux : 25/12).
//
// Trois chemins disent « obligatoire » au bureau Rust :
// - le cran `dev` : le flux SIGNÉ `dev.json` porte un plancher des builds (`lib/desktop-feed-dev.mjs`) ;
// - le cran `store`, pour une BOUTIQUE (Microsoft Store, Mac App Store) : son installation n'a pas de flux
//   signé, elle lit `updates/store-versions.json`. Son bloc y porte alors un plancher, `minVersion` :
//   sous lui l'app montre l'écran plein, dès que la boutique SERT une version qui le lève (le veilleur
//   `store-watch.yml` change `version` à la mise en ligne) — règle du moteur,
//   `core/…/app_update/store_listing.rs`. Posé dès la soumission ACCEPTÉE, jamais baissé : une
//   livraison normale suivante le garde, un appareil qui a manqué l'obligatoire reste bloqué ;
// - le cran `store`, pour LINUX : le flux SIGNÉ `stable.json` porte le même plancher (`minVersion`,
//   `desktop-feed-release.mjs decide --mandatory`), reporté par les livraisons suivantes.
//
// Aux crans `build` et `test`, rien n'est publié : « obligatoire » n'y dirait rien.
import { compareVersions, isVersion } from './versions.mjs';

/** Les blocs du manifeste que lit une installation de boutique. */
export const WINDOWS_BLOCK = 'microsoftStore';
export const MAC_BLOCK = 'macAppStore';
const BLOCKS = [WINDOWS_BLOCK, MAC_BLOCK];

const listOf = (targets) =>
  String(targets ?? '')
    .split(',')
    .map((target) => target.trim())
    .filter(Boolean);

/**
 * Ce qu'un run « obligatoire » peut dire, d'après son cran et ses cibles (les entrées du workflow).
 * `refusal` : le run s'arrête AVANT le bump ; `windows`, `macos`, `linux` : au cran store, qui reçoit
 * son plancher.
 */
export function mandatoryScope({ channel, targets }) {
  const none = { windows: false, macos: false, linux: false };
  if (channel === 'dev') return { refusal: null, ...none };
  if (channel !== 'store') {
    return {
      refusal: `« mandatory » ne vaut qu'au cran dev (flux dev.json) ou au cran store (plancher des boutiques et du flux stable) : au cran ${channel || '?'}, rien n'est publié. Décoche-la.`,
      ...none,
    };
  }
  const wanted = listOf(targets);
  const has = (target) => wanted.includes('all') || wanted.includes(target);
  return { refusal: null, windows: has('windows'), macos: has('macos'), linux: has('linux') };
}

/**
 * Pose le plancher `version` dans le bloc d'une boutique (manifeste déjà lu). Jamais baissé : un
 * plancher plus haut déjà posé reste. Lève si la version ou le bloc manquent.
 */
export function raiseFloor(manifest, version, name = WINDOWS_BLOCK) {
  if (!isVersion(version)) throw new Error(`version illisible : ${version}`);
  if (!BLOCKS.includes(name)) throw new Error(`« ${name} » n'est pas le bloc d'une boutique du bureau (${BLOCKS.join(', ')})`);
  const block = manifest?.[name];
  if (!block || typeof block !== 'object') throw new Error(`bloc ${name} absent du manifeste`);
  const before = isVersion(block.minVersion) ? block.minVersion : null;
  const after = before !== null && compareVersions(before, version) >= 0 ? before : version;
  return {
    manifest: { ...manifest, [name]: { ...block, minVersion: after } },
    before,
    after,
    changed: after !== before,
  };
}

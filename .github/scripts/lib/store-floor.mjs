// L'OBLIGATOIRE d'une livraison du bureau, et le PLANCHER du Microsoft Store (06/12, axe `win-maj`).
//
// Deux chemins disent « obligatoire » au bureau Rust :
// - le cran `dev` : le flux SIGNÉ `dev.json` porte un plancher des builds (`lib/desktop-feed-dev.mjs`) ;
// - le cran `store`, pour WINDOWS : une installation du Microsoft Store n'a pas de flux signé, elle
//   lit `updates/store-versions.json`. Son bloc `microsoftStore` porte alors un plancher, `minVersion` :
//   sous lui l'app montre l'écran plein, dès que le Store SERT une version qui le lève (le veilleur
//   `store-watch.yml` change `version` à la mise en ligne) — règle du moteur,
//   `core/…/app_update/store_listing.rs`. Posé dès la soumission ACCEPTÉE, jamais baissé : une
//   livraison normale suivante le garde, un appareil qui a manqué l'obligatoire reste bloqué.
//
// Aux crans `build` et `test`, rien n'est publié : « obligatoire » n'y dirait rien.
import { compareVersions, isVersion } from './versions.mjs';

/** Le bloc du manifeste que lit une installation du Microsoft Store. */
export const WINDOWS_BLOCK = 'microsoftStore';

const listOf = (targets) =>
  String(targets ?? '')
    .split(',')
    .map((target) => target.trim())
    .filter(Boolean);

/**
 * Ce qu'un run « obligatoire » peut dire, d'après son cran et ses cibles (les entrées du workflow).
 * `refusal` : le run s'arrête AVANT le bump ; `floor` : le plancher Windows sera posé ; `warning` :
 * ce qui part en normale.
 */
export function mandatoryScope({ channel, targets }) {
  const wanted = listOf(targets);
  const all = wanted.includes('all');
  const windows = all || wanted.includes('windows');
  if (channel === 'dev') return { refusal: null, floor: false, warning: null };
  if (channel !== 'store') {
    return {
      refusal: `« mandatory » ne vaut qu'au cran dev (flux dev.json) ou, pour Windows, au cran store (plancher du Microsoft Store) : au cran ${channel || '?'}, rien n'est publié. Décoche-la.`,
      floor: false,
      warning: null,
    };
  }
  if (!windows) {
    return {
      refusal: '« mandatory » au cran store ne vaut que pour Windows (plancher du Microsoft Store) : ajoute windows aux cibles, ou décoche-la.',
      floor: false,
      warning: null,
    };
  }
  const others = all ? ['macos', 'linux'] : wanted.filter((target) => target !== 'windows');
  return {
    refusal: null,
    floor: true,
    warning: others.length
      ? `« mandatory » au cran store : seul Windows reçoit le plancher ; ${others.join(', ')} part en mise à jour normale.`
      : null,
  };
}

/**
 * Pose le plancher `version` dans le bloc Windows du manifeste (objet déjà lu). Jamais baissé : un
 * plancher plus haut déjà posé reste. Lève si la version ou le bloc manquent.
 */
export function raiseFloor(manifest, version) {
  if (!isVersion(version)) throw new Error(`version illisible : ${version}`);
  const block = manifest?.[WINDOWS_BLOCK];
  if (!block || typeof block !== 'object') throw new Error(`bloc ${WINDOWS_BLOCK} absent du manifeste`);
  const before = isVersion(block.minVersion) ? block.minVersion : null;
  const after = before !== null && compareVersions(before, version) >= 0 ? before : version;
  return {
    manifest: { ...manifest, [WINDOWS_BLOCK]: { ...block, minVersion: after } },
    before,
    after,
    changed: after !== before,
  };
}

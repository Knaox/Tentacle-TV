// La connexion DIRECTE à Jellyfin du bureau (H-11, décision de Damien du 29/11) : décidée à la
// COMPILATION par le moteur (`tentacle-core`, fonction `jellyfin-direct`), ÉTEINTE d'office — elle
// ne s'allume que si la livraison le demande (`desktop.yml` › entrée `jellyfin_direct`).
//
// Le piège de la REPRISE (`promote`) : au cran store, macOS et Linux reprennent le binaire DÉJÀ
// testé au lieu d'en construire un. Ce binaire porte la valeur de SON run de test : la reprendre
// sans regarder livrerait la connexion directe allumée alors qu'on la voulait éteinte (ou
// l'inverse). Chaque paquet écrit donc ce qu'il porte (`build-info.json`, dit par le binaire
// lui-même, `apps/desktop/packaging/build-info.sh`) : la Release Linux le garde en pièce jointe, le run
// macOS en artefact nommé par la version ET le numéro de build — et `prepare` REFUSE une reprise
// dont la valeur diffère de la demande, ou ne se lit pas.
//
// Tout est pur ici : les lectures (Release, artefact, App Store Connect) vivent dans
// `desktop-direct-probe.mjs`.

/** L'entrée du workflow (`'true'`, `'false'`, vide : un tag, ou une page qui ne l'envoie pas). */
export function parseJellyfinDirectInput(value) {
  const text = String(value ?? '').trim().toLowerCase();
  if (text === '' || text === 'false') return false;
  if (text === 'true') return true;
  throw new Error(`jellyfin_direct : « true » ou « false », pas « ${value} »`);
}

/** Le contenu de `build-info.json`, ou `null` s'il ne se lit pas. */
export function parseBuildInfo(text) {
  let info;
  try {
    info = JSON.parse(String(text ?? ''));
  } catch {
    return null;
  }
  if (info === null || typeof info !== 'object' || info.schema !== 1) return null;
  if (typeof info.jellyfinDirect !== 'boolean') return null;
  return {
    jellyfinDirect: info.jellyfinDirect,
    version: typeof info.version === 'string' ? info.version : null,
    verified: info.verified !== false,
  };
}

/** Le nom de l'artefact qui garde `build-info.json` d'un build macOS (par version ET build). */
export function buildInfoArtifactName(platform, version, build) {
  return `desktop-build-info-${platform}-${version}-${build}`;
}

const said = (on) => (on ? 'ALLUMÉE' : 'ÉTEINTE');

/**
 * La reprise du binaire testé est-elle permise ?
 * @param {{ label: string, version: string, wanted: boolean, recorded: ReturnType<typeof parseBuildInfo>, source: string }} args
 *   `source` : d'où vient (ou aurait dû venir) le fichier, pour le message.
 * @returns {{ ok: boolean, reason: string }}
 */
export function promoteDirectVerdict({ label, version, wanted, recorded, source }) {
  const retry = `Relance au cran « store » SANS « reprendre ce qui a été testé » (le binaire sera reconstruit avec la valeur demandée), ou refais d'abord le cran « test » avec jellyfin_direct=${wanted}.`;
  if (!recorded) {
    return {
      ok: false,
      reason: `${label} ${version} : le binaire testé ne dit pas s'il porte la connexion directe à Jellyfin (aucun build-info.json lisible — ${source}). ${retry}`,
    };
  }
  if (recorded.version && recorded.version !== version) {
    return {
      ok: false,
      reason: `${label} ${version} : le build-info.json repris est celui de la version ${recorded.version} (${source}). ${retry}`,
    };
  }
  if (recorded.jellyfinDirect !== wanted) {
    return {
      ok: false,
      reason: `${label} ${version} : le binaire testé porte la connexion directe à Jellyfin ${said(recorded.jellyfinDirect)}, la livraison la demande ${said(wanted)} (${source}). ${retry}`,
    };
  }
  return { ok: true, reason: `${label} ${version} : le binaire testé porte la connexion directe ${said(wanted)}, comme demandé (${source}).` };
}

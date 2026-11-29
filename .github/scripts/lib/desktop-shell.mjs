// Quelle coquille livre une version du bureau : Electron jusqu'à la 1.49.x, le bureau GPUI (Rust,
// `apps/desktop/`) à partir de la 1.50.0 — la coquille CEF, prévue pour la 1.50.0, n'a jamais été livrée
// (archivée le 29/11/2026). Zéro dépendance, testée hors ligne (test/desktop-shell.test.mjs).
//
// POURQUOI UNE GARDE. Une 1.50.0 livrée par une autre chaîne partirait sous le numéro réservé au
// bureau GPUI (le Microsoft Store exige un paquet STRICTEMENT plus grand ; les appareils croiraient
// être à jour). La règle vaut dans les deux sens : desktop.yml (GPUI) ne livre jamais un numéro de
// l'ère Electron.
import { compareVersions, isVersion } from './versions.mjs';

export const FIRST_GPUI_VERSION = '1.50.0';
export const SHELLS = ['electron', 'gpui'];

/** La coquille qui livre `version` (« X.Y.Z »). */
export function desktopShellFor(version) {
  if (!isVersion(version)) throw new Error(`version du bureau illisible : ${version}`);
  return compareVersions(version, FIRST_GPUI_VERSION) >= 0 ? 'gpui' : 'electron';
}

/**
 * Le refus d'un workflow qui construit `shell`, ou null s'il peut tourner.
 *   current : versions.json → desktop au commit visé ;  bump : la version demandée (vide = aucune).
 * Un bump vers l'autre coquille est toujours refusé (il pousserait le numéro sur main et poserait
 * le tag). Sans bump, le cran `build` reste permis à la chaîne GPUI : rien ne part, on construit
 * pour voir. PAS à celle d'Electron : son dossier a quitté le dépôt avec la 1.50.0
 * (apps/desktop-electron), un build y échouerait au milieu d'un job, sans dire pourquoi.
 */
export function shellRefusal({ shell, channel, current, bump = '' }) {
  if (!SHELLS.includes(shell)) return `coquille inconnue : ${shell}`;
  const target = bump || current;
  if (!isVersion(target)) return `version du bureau illisible : « ${target} » (versions.json → desktop)`;
  const wanted = desktopShellFor(target);
  if (wanted === shell) return null;
  if (!bump && channel === 'build' && shell !== 'electron') return null;
  const workflow = shell === 'electron' ? 'Electron a quitté le dépôt' : 'desktop.yml construit le bureau GPUI';
  const rule = `la ${FIRST_GPUI_VERSION} est la première version GPUI : < ${FIRST_GPUI_VERSION} = Electron, ≥ ${FIRST_GPUI_VERSION} = GPUI`;
  return bump
    ? `bump du bureau en ${bump} refusé : ${workflow}, et ${rule}. Rien n'a été poussé.`
    : `bureau ${target} au cran ${channel} refusé : ${workflow}, et ${rule}. Rien ne part${shell === 'electron' ? '' : ' (le cran build reste permis)'}.`;
}

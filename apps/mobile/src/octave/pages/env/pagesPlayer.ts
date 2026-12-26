/**
 * Octave mobile — la MUSIQUE vue par les pages : ses gestes (`music`, le moteur) et ce qu'elles en montrent. Un binaire
 * sans le module audio (`null`) : les boutons Lecture ne font rien, rien ne tombe.
 */

import { canPlayMusic, music, useMusic, type MusicView } from "../../player";

export type PagesPlayer = typeof music;

export function usePagesPlayer(): PagesPlayer | null {
  return canPlayMusic() ? music : null;
}

/** Une tranche de la vue : le composant ne se redessine que si elle change. */
export const usePagesPlayerSelector = <T>(select: (view: MusicView) => T): T => useMusic(select);

/** La clé du titre en cours (`null` : rien) — pour marquer « en lecture » dans les listes. */
export const usePagesCurrentKey = (): string | null => useMusic((view) => view.snapshot.current?.key ?? null);

/** Le contexte de la file en cours (une carte d'album ou de mix se reconnaît). */
export const usePagesContextId = (): string | null => useMusic((view) => view.contextId);

/** La musique joue, ou va jouer (chargement). */
export const usePagesWantsPlay = (): boolean => useMusic((view) => view.snapshot.wantsPlay);

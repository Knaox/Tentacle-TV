/**
 * Octave (mobile) — l'onglet « Hors ligne » (lot fl, 30/10) : montré seulement derrière la porte du hors ligne
 * d'Octave (compte de l'appareil, droit `keepOffline`, jamais une session de profil — `useOfflineSurface`), et sa
 * PASTILLE tant que des titres partent (dit par le moteur). Un booléen lu dans le magasin : la barre ne se
 * redessine qu'à la bascule, jamais à chaque progression d'un transfert.
 */

import { useKeptMoving } from "../offline/useKeptMusic";
import { useOfflineSurface } from "../offline/musicOfflineContext";

export interface OfflineTabState {
  shown: boolean;
  running: boolean;
}

export function useOfflineTab(): OfflineTabState {
  const shown = useOfflineSurface().visible;
  const running = useKeptMoving();
  return { shown, running: shown && running };
}

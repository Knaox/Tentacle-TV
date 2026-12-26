/**
 * Quand redemander un dessin du suivi en direct, vu du TÉLÉPHONE : ce que le moteur a décidé de montrer
 * (`liveStep`), le système peut le refuser. PUR.
 *
 * iOS ne laisse DÉMARRER une Live Activity qu'à une app au premier plan, et derrière, le JavaScript est suspendu : ce
 * qui n'a pas été publié avant ne le sera pas avant le retour. On republie donc en passant derrière, et on repose au
 * retour ce qui avait été refusé. Balayée de l'écran verrouillé par la personne, elle ne revient qu'au prochain lot.
 */
import type { AppStateStatus } from "react-native";
import type { OfflineLivePhase } from "@tentacle-tv/core/generated/OfflineLivePhase";

/** Ce que le système a fait du dernier dessin ; `pending` : il n'a pas encore répondu. */
export type LiveSurfaceOutcome = "shown" | "dismissed" | "refused" | "pending";

/** `null` : l'état de l'app n'est pas encore connu. */
export type AppPlace = AppStateStatus | null | undefined;

const goesBehind = (place: AppPlace): boolean => place === "inactive" || place === "background";

/** L'app change de place : faut-il redessiner l'état du moment ? */
export function redrawOnMove(place: AppPlace, wanted: boolean, outcome: LiveSurfaceOutcome): boolean {
  if (!wanted || outcome === "dismissed") return false;
  return place === "active" ? outcome === "refused" : goesBehind(place);
}

/** Un démarrage refusé se retente devant, au plus toutes les dix secondes. */
export const RETRY_EVERY_MS = 10_000;

export const retryNow = (place: AppPlace, outcome: LiveSurfaceOutcome, sinceLastMs: number): boolean =>
  place === "active" && outcome === "refused" && sinceLastMs >= RETRY_EVERY_MS;

/**
 * Quelques secondes d'iOS en plus, derrière : tant que le temps restant n'est pas mesuré (ou que le fichier se
 * finalise), l'activité figée dirait « Calcul du temps restant… » jusqu'au bout. Dès qu'il est publié, on rend la main.
 */
export const wantsMoreTime = (place: AppPlace, shown: OfflineLivePhase | null): boolean =>
  goesBehind(place) && (shown === "estimating" || shown === "finalizing");

/** Le délai rendu, on laisse au dernier dessin le temps d'atteindre le système. */
export const RELEASE_DELAY_MS = 2_000;

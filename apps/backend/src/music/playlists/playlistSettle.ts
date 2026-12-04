/**
 * Octave — attendre que Jellyfin ait APPLIQUÉ une écriture de playlist avant la suivante (vague 4L, priorité du lot).
 *
 * Mesuré sur Jellyfin 10.11.11 (banc, playlist neuve de 1 500 entrées) : un retrait (`DELETE …/Items?entryIds=`) et un
 * ajout (`POST …/Items?ids=`) RÉPONDENT avant que la playlist soit réécrite. Réécrire la fin d'une grande playlist
 * (retirer 750 entrées puis les remettre dans l'ordre voulu) enchaînait l'ajout sur des retraits pas encore appliqués :
 * 1 500 → 1 589 à 2 033 entrées (doublons écrits chez Jellyfin) et un ordre faux, par le serveur comme en direct.
 * Une relecture qui voit le bon total entre les deux suffit (relevé : 1 500, ordre exact). 60 titres : trop court
 * pour se voir.
 */

/** Une relecture toutes les 250 ms, 10 s au plus : au-delà, l'écriture suit quand même (jamais une fin perdue). */
export const SETTLE_STEP_MS = 250;
export const SETTLE_ATTEMPTS = 40;

const wait = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));

/**
 * Relit le nombre d'entrées jusqu'à `expected` : `seen` ; `unknown` (relecture impossible) ou `late` (pas vu dans le
 * temps) — l'appelant continue (un doublon vaut mieux qu'une fin perdue), le journal dit `late`.
 */
export async function waitForCount(
  read: () => Promise<number | null>,
  expected: number,
  sleep: (ms: number) => Promise<void> = wait,
  attempts = SETTLE_ATTEMPTS,
): Promise<"seen" | "unknown" | "late"> {
  for (let attempt = 0; attempt < attempts; attempt += 1) {
    const count = await read();
    if (count === null) return "unknown";
    if (count === expected) return "seen";
    await sleep(SETTLE_STEP_MS);
  }
  return "late";
}

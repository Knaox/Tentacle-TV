/**
 * Octave mobile — les listes de musique viennent du MOTEUR (`octave.musicRows`, `octave.extensionRows`), leurs rangées prêtes à
 * dessiner : lisibles ou non (`rowPlayability.ts`), leur pochette (`../ui/artworkSource.ts`), et ce que la bibliothèque a déjà
 * (`owned.ts`). Les crochets TypeScript des pages les demandent par ici (`rowsPort`, api-client) ; une page passée à
 * `useCoreQuery` les demande elle-même, sous les mêmes noms.
 */
import { askCore, giveMusicRowsToEngine, TentacleApiError, whenCoreDoorSettled, type MusicRowsPort } from "@tentacle-tv/api-client";
import type { Intent } from "@tentacle-tv/core";
import { whenCoreLaunched } from "../../../core/coreLaunch";

/** Ce que les crochets lisent d'un refus : le statut du serveur quand c'est lui qui a refusé. */
const STATUS: Readonly<Record<string, number>> = {
  server_unauthorized: 401, server_forbidden: 403, server_not_found: 404, octave_not_available: 404, rate_limited: 429, server_error: 500, server_unavailable: 503,
};

/** Un refus du moteur, tel que l'aurait levé l'appel au serveur ; sans réponse du serveur, une panne de réseau. */
export function refusalOf(code: string): Error {
  const status = STATUS[code];
  return status === undefined ? new TypeError(`octave: ${code}`) : new TentacleApiError(code, status);
}

type OctaveIntent = Extract<Intent, { domain: "octave" }>;

async function rows<T>(intent: OctaveIntent): Promise<T> {
  // Un lien vers l'app fermée monte Octave avant que le moteur soit lancé : la porte dirait qu'il n'y en a pas.
  await whenCoreLaunched();
  const door = await whenCoreDoorSettled();
  if (!door) throw refusalOf("no_core");
  const answer = await askCore(door, intent);
  if (!answer.ok) throw refusalOf(answer.code);
  return answer.data as T;
}

/** Ce qui n'est pas une liste de rangées : le moteur le rend tel quel. */
const PLAIN: ReadonlySet<string> = new Set(["match", "status", "listPrefs"]);

export const engineRows: MusicRowsPort = {
  music: (call) => rows({ domain: "octave", type: PLAIN.has(call.call) ? "music" : "musicRows", ...call } as OctaveIntent),
  extension: (call) => rows({ domain: "octave", type: "extensionRows", ...call } as OctaveIntent),
};

giveMusicRowsToEngine(engineRows);

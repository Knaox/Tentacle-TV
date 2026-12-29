/**
 * Octave (mobile) — l'extension musique de CE serveur pour ce compte, ou `null` : dite par le moteur
 * (`octave.extension › provider`, qui lit et valide le contrat de l'extension active), gardée pour l'ouverture suivante.
 * `null` : rien hors bibliothèque, ou pas encore su. Une panne ne la fait pas disparaître.
 */

import { useCoreQuery, type MusicProvider } from "@tentacle-tv/api-client";

export function useMobileMusicProvider(): MusicProvider | null {
  const { data } = useCoreQuery({ domain: "octave", type: "extension", call: "provider" });
  return (data ?? null) as MusicProvider | null;
}

import { connectivityCaseOf, connectivityCopy, type ConnectivityCopy } from "@tentacle-tv/shared";
import type { ConnectivitySnapshot } from "./connectivityStore";

/** Sans serveur Tentacle, tout ce qui n'est pas le réseau de l'appareil est Jellyfin qui ne répond pas. */
const JELLYFIN_ALONE: ConnectivityCopy = { titleKey: "errors:connectivityJellyfinTitle", hintKey: "errors:connectivityJellyfinAloneHint" };

/**
 * Les clés, QUALIFIÉES par leur espace, qui disent POURQUOI l'application est
 * hors ligne — les trois cas de la règle partagée (`connectivityCase.ts`) :
 * l'appareil sans réseau, le serveur Tentacle muet, Jellyfin injoignable.
 * Une seule formulation pour le message de bascule, la bulle d'état et l'état
 * vide : deux textes qui divergent sur la même panne feraient douter de l'un
 * des deux. Sans cause connue, le serveur — celui à qui l'app parle.
 */
export function offlineReasonCopy({ reason, jellyfinAlone }: Pick<ConnectivitySnapshot, "reason" | "jellyfinAlone">): ConnectivityCopy {
  const kind = connectivityCaseOf(reason) ?? "server";
  return jellyfinAlone && kind !== "device" ? JELLYFIN_ALONE : connectivityCopy(kind);
}

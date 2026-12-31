import { useCoreQuery } from "@tentacle-tv/api-client";

/**
 * L'adresse du serveur, telle que le MOTEUR la dit : la même qu'au bureau et sur le mobile (hôte et chemin, jamais le
 * protocole ni un identifiant). Le premier écran de la TV servi par lui, et l'exemple à suivre : une question, sa réponse,
 * aucune durée ni règle ici.
 *
 * Tant qu'il n'a pas répondu, l'adresse retenue par l'app, que l'écran sait déjà écrire.
 */
export function useServerLabel(serverUrl: string): string {
  const asked = useCoreQuery(serverUrl ? { domain: "session", type: "serverAddressLabels", urls: [serverUrl] } : null, {
    select: (labels) => labels[0] ?? "",
  });
  return asked.data || serverUrl;
}

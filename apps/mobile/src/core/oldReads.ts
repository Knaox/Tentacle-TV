/**
 * TRANSITION — ce que l'app lit encore en TypeScript, tenu par ce que le MOTEUR entend. Il est seul à écouter le serveur : ses
 * réponses à lui se relisent d'elles-mêmes (`attachCoreData`) ; restent la musique d'Octave et les rappels masqués, sous les
 * règles d'avant. Part avec la dernière de ces lectures.
 */
import { onCoreDoorReady } from "@tentacle-tv/api-client";
import type { CoreEvent } from "@tentacle-tv/core";
import type { Query, QueryClient } from "@tanstack/react-query";

/** Les réponses du moteur, et ce qui ne dépend pas des droits : la configuration du serveur. */
const ELSEWHERE = new Set(["core", "app-config"]);
const dependsOnRights = ({ queryKey }: Pick<Query, "queryKey">): boolean => !ELSEWHERE.has(String(queryKey[0]));

export function heardByOldReads(client: QueryClient, event: CoreEvent): void {
  if (event.domain === "accounts" && event.type === "access") {
    // Le compte a retrouvé l'accès : ce qui lui avait été refusé se redemande.
    if (event.page === null) void client.invalidateQueries({ predicate: dependsOnRights });
    return;
  }
  if (event.domain !== "freshness") return;
  if (event.type === "rights") {
    // Un droit changé au bureau : ce qui est montré se relit, le reste s'oublie.
    client.removeQueries({ type: "inactive", predicate: dependsOnRights });
    void client.invalidateQueries({ predicate: dependsOnRights });
  } else if (event.type === "stale" && event.about.includes("preferences")) {
    void client.invalidateQueries({ queryKey: ["hints"] });
  }
}

export function followOldReads(client: QueryClient): void {
  onCoreDoorReady((door) => void door.subscribe((event) => heardByOldReads(client, event)));
}

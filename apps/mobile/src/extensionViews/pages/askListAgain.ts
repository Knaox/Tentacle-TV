/**
 * REDEMANDER LES EXTENSIONS à un serveur qui n'avait pas répondu : le moteur lui redemande d'abord ce qu'il sait faire, puis leur
 * liste. Sans bruit : tant qu'il se tait, ce qui est montré ne bouge pas.
 */
import type { QueryClient } from "@tanstack/react-query";
import { askOrRefuse, coreKey } from "@tentacle-tv/api-client";
import { listIntent } from "./useExtensionList";

let asking: Promise<boolean> | null = null;

const LIST: ReadonlySet<string | undefined> = new Set(["extensionList", "extensionListKept"]);

/** Ce qui se demandait des extensions pendant la panne : un refus, ou une réponse vide (l'état d'un titre) qui n'en était pas une. */
function toAskAgain({ queryKey: [root, asked] }: { queryKey: readonly unknown[] }): boolean {
  const intent = asked as { domain?: string; type?: string } | null;
  return root === "core" && intent?.domain === "extensions" && !LIST.has(intent.type);
}

async function ask(client: QueryClient, lang: string): Promise<boolean> {
  try {
    const intent = listIntent(lang);
    client.setQueryData(coreKey(intent), await askOrRefuse(intent));
    await client.refetchQueries({ predicate: toAskAgain, type: "active" });
    return true;
  } catch {
    return false;
  }
}

/** Un seul essai à la fois, quel qu'en soit le nombre de demandeurs. Rend `true` si le serveur a répondu. */
export function askListAgain(client: QueryClient, lang: string): Promise<boolean> {
  asking ??= ask(client, lang).finally(() => { asking = null; });
  return asking;
}

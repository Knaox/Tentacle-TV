/**
 * REDEMANDER LES PAGES D'EXTENSION à un serveur qui n'avait pas répondu : d'abord ce qu'il sait faire (le moteur ne le relit pas
 * de lui-même), puis ses pages. Sans bruit : tant qu'il se tait, ce qui est montré ne bouge pas.
 */
import type { QueryClient } from "@tanstack/react-query";
import { askOrRefuse, coreKey, getCoreFeatures } from "@tentacle-tv/api-client";
import { pagesIntent } from "./useNativePages";

let asking: Promise<boolean> | null = null;

const PAGES: ReadonlySet<string | undefined> = new Set(["viewPages", "viewPagesKept"]);

/** Ce qui se demandait des extensions pendant la panne : un refus, ou une réponse vide (l'état d'un titre) qui n'en était pas une. */
function toAskAgain({ queryKey: [root, asked], state }: { queryKey: readonly unknown[]; state: { status: string } }): boolean {
  if (root === "plugins") return asked === "active" && state.status === "error";
  const intent = asked as { domain?: string; type?: string } | null;
  return root === "core" && intent?.domain === "extensions" && !PAGES.has(intent.type);
}

async function ask(client: QueryClient, lang: string): Promise<boolean> {
  try {
    // Déjà su : le relire devant un serveur muet l'effacerait.
    if (!getCoreFeatures().byKey.get("extensions.views")?.available) await askOrRefuse({ domain: "capabilities", type: "refresh" });
    const intent = pagesIntent(lang);
    client.setQueryData(coreKey(intent), await askOrRefuse(intent));
    await client.refetchQueries({ predicate: toAskAgain, type: "active" });
    return true;
  } catch {
    return false;
  }
}

/** Un seul essai à la fois, quel qu'en soit le nombre de demandeurs. Rend `true` si le serveur a répondu. */
export function askPagesAgain(client: QueryClient, lang: string): Promise<boolean> {
  asking ??= ask(client, lang).finally(() => { asking = null; });
  return asking;
}

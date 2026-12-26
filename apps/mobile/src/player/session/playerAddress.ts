/**
 * L'adresse du lecteur (`/watch/<titre>?…`), dans les deux sens. ⚠️ Elle traverse : liens profonds, notifications et
 * « Regarder ensemble » l'écrivent aussi, et `version` y est depuis la 1.21.
 */
export interface WatchAddress {
  itemId: string;
  version?: string | null;
  startSeconds?: number | null;
  fromServer?: boolean;
}

export function playerHref({ itemId, version, startSeconds, fromServer }: WatchAddress): string {
  const query = [
    version ? `version=${encodeURIComponent(version)}` : "",
    startSeconds != null ? `start=${startSeconds}` : "",
    fromServer ? "source=server" : "",
  ].filter(Boolean);
  return `/watch/${encodeURIComponent(itemId)}${query.length > 0 ? `?${query.join("&")}` : ""}`;
}

/** Les paramètres d'expo-router : un paramètre répété arrive en liste, le premier vaut. */
export function readWatchAddress(params: Record<string, string | string[] | undefined>): WatchAddress {
  const one = (name: string): string | undefined => {
    const value = params[name];
    return Array.isArray(value) ? value[0] : value;
  };
  const start = Number(one("start") ?? Number.NaN);
  return {
    itemId: one("itemId") ?? "",
    version: one("version") || null,
    startSeconds: Number.isFinite(start) && start >= 0 ? start : null,
    fromServer: one("source") === "server",
  };
}

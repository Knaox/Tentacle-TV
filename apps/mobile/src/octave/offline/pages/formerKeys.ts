/**
 * Octave (mobile) — TRANSITION : le nom qu'une question du moteur a encore dans l'ancien cache des pages lues par les crochets
 * TypeScript (`["music", …]`). Une page passée à `useCoreQuery` n'en a plus besoin : ce fichier s'éteint avec la dernière. PUR.
 */
import type { QueryKey } from "@tanstack/react-query";
import { externalEntityKey, musicKeys, musicPendingKey } from "@tentacle-tv/api-client";
import type { MusicListKey } from "@tentacle-tv/shared/music";
import type { AskedIntent } from "./keptPages";

/** L'extension d'une réponse d'ailleurs : la question ne la nomme pas, ses titres si. */
const pluginOf = (data: unknown): string | null =>
  (data as { items?: { track?: { external?: { pluginId?: string } | null } }[] } | null)?.items?.[0]?.track?.external?.pluginId ?? null;

const text = (value: unknown): string => (typeof value === "string" ? value : "");

function libraryKey(intent: AskedIntent): QueryKey | null {
  const id = text(intent.id);
  switch (intent.call) {
    case "home": return musicKeys.home();
    case "playlists": return musicKeys.playlists();
    case "shelves": return musicKeys.shelves();
    case "playlist": return musicKeys.playlist(id);
    case "album": return musicKeys.album(id);
    case "artist": return musicKeys.artist(id);
    case "albums": return musicKeys.albums(intent.sort as Parameters<typeof musicKeys.albums>[0], intent.limit as number);
    case "artists": return musicKeys.artists(intent.limit as number);
    case "liked": return musicKeys.liked(intent.limit as number);
    default: return null;
  }
}

function elsewhereKey(intent: AskedIntent, data: unknown): QueryKey | null {
  if (intent.call === "pending") {
    const plugin = pluginOf(data);
    return plugin ? musicPendingKey(plugin) : null;
  }
  const key = (data as { key?: unknown } | null)?.key;
  const kind = intent.call === "album" || intent.call === "artist" || intent.call === "playlist" ? intent.call : null;
  return kind && typeof key === "string" ? externalEntityKey(kind, key) : null;
}

export function formerKeyOf(intent: AskedIntent, data: unknown): QueryKey | null {
  if (intent.type === "musicRows") return libraryKey(intent);
  if (intent.type === "extensionRows") return elsewhereKey(intent, data);
  if (intent.type !== "music") return null;
  if (intent.call === "status") return musicKeys.status();
  return intent.call === "listPrefs" ? musicKeys.listPrefs(text(intent.key) as MusicListKey) : null;
}

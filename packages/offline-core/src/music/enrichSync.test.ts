/**
 * Vague 4M (M-18) — une playlist gardée ET enrichie : ses suggestions ne se transfèrent pas, sauf celles que le
 * serveur dit `keepOffline` (assez d'écoutes complètes) ; Enrichir illisible : la playlist reste telle qu'elle est.
 */

import { describe, expect, it } from "vitest";
import type { MusicEnrichSuggestion, MusicPlaylistEntry } from "@tentacle-tv/shared/music";
import { readPlaylistsWith, type SyncReadApi } from "./syncInputs";
import { musicTrack } from "./testing/fixtures";

const entry = (key: string, index: number): MusicPlaylistEntry => ({ entryId: `e${index}`, position: index, track: musicTrack(key) });
const suggestion = (key: string, after: string | null, keepOffline: boolean): MusicEnrichSuggestion => ({ id: `s-${key}`, track: musicTrack(key), after, plays: keepOffline ? 4 : 1, keepOffline });

function api(enrich?: SyncReadApi["enrich"]): SyncReadApi {
  return {
    playlist: async () => ({ entries: [entry("jf:a", 0), entry("jf:b", 1)] }),
    externalPlaylist: async () => null,
    pending: async () => ({ items: [] }),
    matchRequest: () => null,
    match: async () => ({ tracks: [] }),
    plan: async () => ({ tracks: [], refused: [] }),
    ...(enrich ? { enrich } : {}),
  };
}

const COLLECTION = { key: "playlist:jf:p1", kind: "playlist" as const, title: "Nuit", subtitle: null, coverItemId: null, trackKeys: ["jf:a", "jf:b"], updatedAt: 0 };
const read = async (a: SyncReadApi) => (await readPlaylistsWith(a, [COLLECTION], null)).get(COLLECTION.key)?.map((t) => t.key);

describe("une playlist gardée et enrichie", () => {
  it("sans Enrichir (serveur d'avant, coupé) : ses titres seulement", async () => {
    expect(await read(api())).toEqual(["jf:a", "jf:b"]);
    expect(await read(api(async () => null))).toEqual(["jf:a", "jf:b"]);
  });

  it("les suggestions ne se transfèrent pas avant assez d'écoutes complètes ; après, à leur place", async () => {
    const enrich = async () => [suggestion("jf:s1", "jf:a", true), suggestion("jf:s2", null, false)];
    expect(await read(api(enrich))).toEqual(["jf:a", "jf:s1", "jf:b"]);
  });

  it("Enrichir illisible : la playlist n'est pas relue (elle reste telle qu'elle est gardée)", async () => {
    const out = await readPlaylistsWith(api(async () => { throw new Error("panne"); }), [COLLECTION], null);
    expect(out.has(COLLECTION.key)).toBe(false);
  });
});

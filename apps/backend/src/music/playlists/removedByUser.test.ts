/**
 * Vague 4M, M-19 — journaux du serveur de Damien (05/12, 00:23 UTC) : il retire « Jane! » (le mauvais fichier) de sa
 * playlist, ajoute la version de YouTube Music par l'extension ; l'extension la reconnaît dans la bibliothèque et y
 * REMET l'élément retiré. Un titre que l'utilisateur vient de retirer n'y revient pas par une extension sans geste.
 */

import { beforeEach, describe, expect, it, vi } from "vitest";
import { playlistInsert } from "../host/jellyfinMusicHost";
import { insertIntoPlaylist, removeFromPlaylist } from "./playlistService";
import { resetPlaylistMemoForTests } from "./playlistJellyfin";
import { REMOVED_HOLD_MS, heldOut, noteRemovedByUser, resetRemovedByUserForTests } from "./removedByUser";

const { jf, inserted } = vi.hoisted(() => ({ jf: { items: [] as string[] }, inserted: [] as string[][] }));

const OWNER = "a".repeat(32);
const P = "c".repeat(32);
const X = "e".repeat(32);
const Y = "f".repeat(32);

function answer(method: string, path: string): { ok: boolean; status?: number; data?: unknown } {
  const url = new URL(`http://jf${path}`);
  if (method === "GET" && path.startsWith(`/Items/${P}`)) return { ok: true, data: { Id: P, Type: "Playlist", CanDelete: true, Name: "Ma playlist" } };
  if (!path.startsWith(`/Playlists/${P}/Items`)) return { ok: false, status: 404 };
  if (method === "GET") return { ok: true, data: { Items: jf.items.map((Id) => ({ Id, PlaylistItemId: Id })), TotalRecordCount: jf.items.length } };
  if (method === "DELETE") {
    const gone = new Set((url.searchParams.get("entryIds") ?? "").split(","));
    jf.items = jf.items.filter((id) => !gone.has(id));
    return { ok: true };
  }
  for (const id of (url.searchParams.get("ids") ?? "").split(",")) if (!jf.items.includes(id)) jf.items.push(id);
  return { ok: true };
}

vi.mock("../jellyfin/musicJellyfin", async (original) => ({
  ...(await original<typeof import("../jellyfin/musicJellyfin")>()),
  jfAdmin: async (path: string, options: { method?: string } = {}) => {
    const r = answer(options.method ?? "GET", path);
    return r.ok ? { ok: true, data: r.data } : { ok: false, failure: "invalid", status: r.status };
  },
  jfWrite: async (path: string, method: string) => {
    const r = answer(method, path);
    return r.ok ? { ok: true } : { ok: false, status: r.status };
  },
}));
vi.mock("../events/musicLiveEvents", () => ({ tellPlaylistChanged: () => undefined }));
// L'insertion de l'extension elle-même (verrou, place dans la source) : seulement ce qui lui parvient.
vi.mock("../playlistSource/sourcePlacement", () => ({
  insertFromHost: async (_user: string, _playlist: string, ids: string[]) => {
    inserted.push(ids);
    return { ok: true, value: 0 };
  },
  markSourceRemoved: async () => false,
}));

beforeEach(() => {
  resetPlaylistMemoForTests();
  resetRemovedByUserForTests();
  jf.items = [X, "b"];
  inserted.length = 0;
});

describe("M-19 : un titre retiré par l'utilisateur ne revient pas par une extension", () => {
  it("retiré, puis l'extension veut le remettre (l'ajout d'un titre qu'elle reconnaît dans la bibliothèque) : laissé dehors, et dit", async () => {
    expect((await removeFromPlaylist(OWNER, P, X)).ok).toBe(true);
    const told = await playlistInsert({ userId: OWNER, playlistId: P, itemIds: [X], position: 0, addedAt: Date.now() });
    expect(told).toEqual({ ok: true, skipped: "removedByUser" });
    expect(inserted).toEqual([]);
  });

  it("parmi d'autres : seulement lui reste dehors", async () => {
    await removeFromPlaylist(OWNER, P, X);
    await playlistInsert({ userId: OWNER, playlistId: P, itemIds: [X, Y], position: 0 });
    expect(inserted).toEqual([[Y]]);
  });

  it("l'utilisateur le remet lui-même (un geste) : l'extension peut de nouveau le poser", async () => {
    await removeFromPlaylist(OWNER, P, X);
    expect((await insertIntoPlaylist(OWNER, P, [X], 0)).ok).toBe(true);
    expect(heldOut(P, [X])).toEqual([]);
    expect(await playlistInsert({ userId: OWNER, playlistId: P, itemIds: [X], position: 0 })).toEqual({ ok: true, position: 0 });
  });

  it("au bout de 24 h, plus rien ne le retient ; une autre playlist n'est jamais concernée", () => {
    noteRemovedByUser(P, X, 1_000);
    expect(heldOut(P, [X], 1_000 + REMOVED_HOLD_MS - 1)).toEqual([X]);
    expect(heldOut(P, [X], 1_000 + REMOVED_HOLD_MS)).toEqual([]);
    expect(heldOut("d".repeat(32), [X], 1_000)).toEqual([]);
  });
});

/**
 * Vague 4M, M-19 (Damien, 05/12 : « je viens de mettre "Jane!" dans ma playlist… elle a disparu, et c'est pas la
 * première fois ») — un titre ajouté à la main ne disparaît JAMAIS. Un ajout « en tête » (le défaut, `newTracksPlace`)
 * réécrit TOUTE la playlist chez Jellyfin : tout retirer, puis tout remettre par lots. Deux façons d'y perdre des
 * titres, face à un Jellyfin simulé :
 * - un lot de remise refusé deux fois (Jellyfin lent ou en panne passagère) : la fin déjà retirée n'était jamais remise ;
 * - un titre posé PENDANT la réécriture par une écriture hors du verrou du serveur (un autre client de Jellyfin, le
 *   bureau en connexion directe) : la reprise ramenait la playlist à l'ordre voulu, et l'en retirait.
 */

import { beforeEach, describe, expect, it, vi } from "vitest";
import { insertIntoPlaylist, reorderPlaylist } from "./playlistService";
import { resetPlaylistMemoForTests } from "./playlistJellyfin";

const { jf } = vi.hoisted(() => ({
  jf: {
    items: [] as string[],
    posts: 0,
    /** Les numéros (à partir de 1) des ajouts que Jellyfin refuse (503). */
    failing: new Set<number>(),
    /** Une écriture hors du serveur, au premier retrait de la réécriture. */
    foreign: null as string | null,
  },
}));

const OWNER = "a".repeat(32);
const P = "c".repeat(32);

function answer(method: string, path: string): { ok: boolean; status?: number; data?: unknown } {
  const url = new URL(`http://jf${path}`);
  if (method === "GET" && path.startsWith(`/Items/${P}`)) return { ok: true, data: { Id: P, Type: "Playlist", CanDelete: true, Name: "Ma playlist" } };
  if (!path.startsWith(`/Playlists/${P}/Items`)) return { ok: false, status: 404 };
  if (method === "GET") return { ok: true, data: { Items: jf.items.map((Id) => ({ Id, PlaylistItemId: `e-${Id}` })), TotalRecordCount: jf.items.length } };
  if (method === "DELETE") {
    const gone = new Set((url.searchParams.get("entryIds") ?? "").split(","));
    jf.items = jf.items.filter((id) => !gone.has(`e-${id}`));
    if (jf.foreign) {
      jf.items.push(jf.foreign);
      jf.foreign = null;
    }
    return { ok: true };
  }
  jf.posts += 1;
  if (jf.failing.has(jf.posts)) return { ok: false, status: 503 };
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
// L'attente d'une écriture « vue » (10 s au plus) : trois relectures sans pause suffisent au faux Jellyfin.
vi.mock("./playlistSettle", async (original) => {
  const real = await original<typeof import("./playlistSettle")>();
  return { ...real, waitForCount: (read: () => Promise<number | null>, expected: number) => real.waitForCount(read, expected, async () => undefined, 3) };
});

beforeEach(() => {
  resetPlaylistMemoForTests();
  jf.items = ["a", "b", "c", "d"];
  jf.posts = 0;
  jf.failing.clear();
  jf.foreign = null;
});

describe("M-19 : une réécriture de playlist ne perd jamais un titre", () => {
  it("un lot de remise refusé deux fois en pleine réécriture : rien de perdu, le titre ajouté compris", async () => {
    // 1er ajout : « x » à la fin ; puis la réécriture (tout retiré) remet [x, a, b, c, d] — refusée deux fois.
    jf.failing = new Set([2, 3]);
    await insertIntoPlaylist(OWNER, P, ["x"], 0);
    expect([...jf.items].sort()).toEqual(["a", "b", "c", "d", "x"]);
  });

  it("un titre posé hors du serveur PENDANT la réécriture y reste", async () => {
    jf.foreign = "n";
    expect((await insertIntoPlaylist(OWNER, P, ["x"], 0)).ok).toBe(true);
    expect(jf.items).toContain("n");
    expect(jf.items.slice(0, 5)).toEqual(["x", "a", "b", "c", "d"]);
  });

  it("un autre client écrit pendant la réécriture : un seul lot attend « pas vu à temps », pas tous", async () => {
    jf.items = Array.from({ length: 300 }, (_, k) => `v${k}`);
    jf.foreign = "n";
    const warn = vi.spyOn(console, "warn").mockImplementation(() => undefined);
    expect((await insertIntoPlaylist(OWNER, P, ["x"], 0)).ok).toBe(true);
    const late = warn.mock.calls.filter(([line]) => String(line).includes("pas vue à temps")).length;
    warn.mockRestore();
    expect(jf.items).toHaveLength(302);
    expect(late).toBeLessThanOrEqual(1);
  });

  it("idem pendant un glisser", async () => {
    jf.foreign = "n";
    expect((await reorderPlaylist(OWNER, P, ["e-d", "e-c", "e-b", "e-a"])).ok).toBe(true);
    expect(jf.items).toContain("n");
    expect(jf.items.filter((id) => id !== "n")).toEqual(["d", "c", "b", "a"]);
  });
});

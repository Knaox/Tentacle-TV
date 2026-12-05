import { describe, expect, it } from "vitest";
import type { MusicEnrichSuggestion } from "../../music";
import { libraryTrack, externalTrack } from "../fixtures";
import type { ListRow } from "../pendingMerge";
import { enrichListRows, entryMove, keptPlaylistTracks, suggestionRowKey } from "./enrichRows";

/** M-18 — Enrichir : les suggestions à leur place stable, marquées ; hors ligne, seules les `keepOffline`. */

const row = (id: string): ListRow => ({ rowKey: `jf:${id}`, track: libraryTrack(id), pending: null, entryId: `e-${id}` });
const suggestion = (id: string, after: string | null, keepOffline = false): MusicEnrichSuggestion => ({
  id,
  track: externalTrack("x", id),
  after,
  plays: keepOffline ? 3 : 0,
  keepOffline,
});
const rows = [row("a"), row("b"), row("c")];
const keys = (list: readonly ListRow[]) => list.map((r) => r.rowKey);

describe("les rangées affichées", () => {
  it("sans suggestion : la même liste", () => {
    expect(enrichListRows(rows, [])).toBe(rows);
  });

  it("chaque suggestion après son ancre, en tête sans ancre, à la fin si l'ancre a disparu", () => {
    const out = enrichListRows(rows, [suggestion("s1", "jf:a"), suggestion("s0", null), suggestion("s9", "jf:gone"), suggestion("s2", "jf:a")]);
    expect(keys(out)).toEqual(["suggestion:s0", "jf:a", "suggestion:s1", "suggestion:s2", "jf:b", "jf:c", "suggestion:s9"]);
  });

  it("une rangée suggérée n'est pas une entrée : ni entryId, et elle dit sa suggestion", () => {
    const [first] = enrichListRows(rows, [suggestion("s0", null, true)]);
    expect(first).toMatchObject({ rowKey: suggestionRowKey("s0"), entryId: null, pending: null, suggestion: { id: "s0", keepOffline: true, plays: 3 } });
  });

  it("la place suit l'ORDRE AFFICHÉ (tri, recherche) : après la première rangée de son ancre", () => {
    const sorted = [row("c"), row("a"), row("b")];
    expect(keys(enrichListRows(sorted, [suggestion("s1", "jf:a")]))).toEqual(["jf:c", "jf:a", "suggestion:s1", "jf:b"]);
  });
});

describe("ce qu'une playlist gardée garde", () => {
  it("jamais une suggestion avant assez d'écoutes complètes", () => {
    const tracks = rows.map((r) => r.track);
    expect(keptPlaylistTracks(tracks, [suggestion("s1", "jf:a")]).map((t) => t.key)).toEqual(["jf:a", "jf:b", "jf:c"]);
  });

  it("une suggestion `keepOffline` se garde, à sa place", () => {
    const tracks = rows.map((r) => r.track);
    const out = keptPlaylistTracks(tracks, [suggestion("s1", "jf:b", true), suggestion("s2", "jf:a")]);
    expect(out.map((t) => t.key)).toEqual(["jf:a", "jf:b", externalTrack("x", "s1").key, "jf:c"]);
  });
});

describe("glisser une playlist enrichie (web)", () => {
  // Affiché : a, s1, b, c  (s1 après a)
  const shown = enrichListRows(rows, [suggestion("s1", "jf:a")]);

  it("une suggestion ne se glisse pas", () => {
    expect(entryMove(shown, 1, 3)).toBeNull();
  });

  it("le rang parmi les entrées seules", () => {
    expect(entryMove(shown, 0, 3)).toEqual({ from: 0, to: 2 }); // a tout en bas
    expect(entryMove(shown, 3, 0)).toEqual({ from: 2, to: 0 }); // c tout en haut
    expect(entryMove(shown, 2, 0)).toEqual({ from: 1, to: 0 }); // b au-dessus de a
  });

  it("passer par-dessus une suggestion seule ne change rien", () => {
    expect(entryMove(shown, 0, 1)).toBeNull();
  });
});

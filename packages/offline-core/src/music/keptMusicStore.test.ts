/**
 * Le magasin commun : la liste du compte de l'appareil, la progression sans
 * relecture, un titre renommé retrouvé sous sa clé d'aujourd'hui.
 */

import { afterEach, describe, expect, it, vi } from "vitest";
import type { KeptMusicTrack } from "../core/musicLibrary";
import { createKeptMusicStore, PROGRESS_REST_MS, type KeptMusicPort } from "./keptMusicStore";
import { keptTrack } from "./testing/fixtures";

function setup(tracks: KeptMusicTrack[], owner: string | null = "compte") {
  let progress: ((fileId: number, bytes: number, expected: number | null) => void) | null = null;
  let changed: (() => void) | null = null;
  const port: KeptMusicPort = {
    enabled: () => true,
    ownerUserId: () => owner,
    list: async () => ({ tracks, collections: [] }),
    listen: (onChanged, onProgress) => {
      changed = onChanged;
      progress = onProgress;
    },
  };
  return { store: createKeptMusicStore(port), progress: () => progress!, changed: () => changed! };
}

afterEach(() => void vi.useRealTimers());

describe("createKeptMusicStore", () => {
  it("lit la liste du compte, et la progression avance sans relire", async () => {
    const s = setup([keptTrack("jf:a", { fileId: 3, status: "queued", bytesDone: 0 })]);
    s.store.start();
    await s.store.refresh();
    expect(s.store.state().loaded).toBe(true);
    expect(s.store.completeTrack("jf:a")).toBeNull();
    s.progress()(3, 50, 100);
    expect(s.store.state().byKey.get("jf:a")).toMatchObject({ status: "downloading", bytesDone: 50 });
  });

  it("vingt titres qui avancent ensemble : la liste ne se refait pas à chaque octet, et chacun finit à sa place", async () => {
    vi.useFakeTimers();
    const many = Array.from({ length: 20 }, (_, n) => keptTrack(`jf:${n}`, { fileId: n + 1, status: "queued", bytesDone: 0 }));
    const s = setup(many);
    await s.store.refresh();
    s.store.start();
    await vi.advanceTimersByTimeAsync(0);
    let told = 0;
    s.store.subscribe(() => void (told += 1));
    for (let step = 1; step <= 10; step += 1) for (let n = 1; n <= 20; n += 1) s.progress()(n, step * 10, 100);
    expect(told).toBe(1);
    await vi.advanceTimersByTimeAsync(PROGRESS_REST_MS);
    expect(told).toBe(2);
    expect(s.store.state().tracks.every((track) => track.bytesDone === 100)).toBe(true);
    await vi.advanceTimersByTimeAsync(PROGRESS_REST_MS * 5);
    expect(told).toBe(2);
  });

  it("un titre fini ne repart pas : un octet annoncé plus tôt arrive après la liste", async () => {
    vi.useFakeTimers();
    const track = keptTrack("jf:a", { fileId: 3, status: "downloading", bytesDone: 0 });
    const list = [track];
    const s = setup(list);
    s.store.start();
    await vi.advanceTimersByTimeAsync(0);
    s.progress()(3, 50, 100);
    s.progress()(3, 90, 100);
    list[0] = { ...track, status: "complete", bytesDone: 100 };
    await s.store.refresh();
    await vi.advanceTimersByTimeAsync(PROGRESS_REST_MS * 2);
    expect(s.store.completeTrack("jf:a")?.bytesDone).toBe(100);
  });

  it("sans compte : une liste vide, connue", async () => {
    const s = setup([keptTrack("jf:a")], null);
    await s.store.refresh();
    expect(s.store.state()).toMatchObject({ loaded: true, userId: null, tracks: [] });
  });

  it("un titre renommé mène à la copie d'hier", async () => {
    const s = setup([keptTrack("ext:s:imp:1")]);
    await s.store.refresh();
    s.store.setRenames(new Map([["ext:s:ytm:t:1", ["ext:s:imp:1"]]]));
    expect(s.store.completeTrack("ext:s:ytm:t:1")?.trackKey).toBe("ext:s:imp:1");
  });
});

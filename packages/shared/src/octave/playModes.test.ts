import { describe, expect, it, vi } from "vitest";
import type { MusicTrack, PlaybackSource } from "../music";
import { createFakeEngine } from "./fakeEngine";
import { libraryTrack } from "./fixtures";
import { OctavePlayer } from "./octavePlayer";
import { queueActions } from "./octaveQueueActions";
import { PlaybackReporter } from "./playbackReports";
import { attachPlayModes, OCTAVE_PLAY_MODES_KEY, parsePlayModes, serializePlayModes } from "./playModes";
import { restorePlayback } from "./octaveResume";
import { SourceCache } from "./sourceCache";

/** Octave (M-17) — la répétition et l'aléatoire retenus par l'appareil, repris au lancement suivant. */

function sourceOf(key: string): PlaybackSource {
  return { trackKey: key, url: `/src/${key}`, origin: "library", complete: true, sizeBytes: null, durationMs: 200_000, format: null, replayGain: null, expiresAt: null };
}

function newPlayer(): OctavePlayer {
  const sources = new SourceCache({ library: async (id: string) => sourceOf(`jf:${id}`), external: async (_t: MusicTrack) => null, now: () => 0 });
  const reporter = new PlaybackReporter({ library: () => {}, externalPlayed: () => {}, now: () => 0 });
  return new OctavePlayer({ engine: createFakeEngine(), sources, reporter, prefetchExternal: () => {}, skipDelayMs: 0 });
}

function memoryStorage(initial: Record<string, string> = {}) {
  const map = new Map(Object.entries(initial));
  return { map, getItem: (k: string) => map.get(k) ?? null, setItem: vi.fn((k: string, v: string) => void map.set(k, v)) };
}

const tracks = ["a", "b", "c"].map((id) => libraryTrack(id));

describe("lecture de la clé", () => {
  it("absente ou illisible : rien de répété, rien de battu", () => {
    expect(parsePlayModes(null)).toEqual({ shuffle: false, repeat: "off" });
    expect(parsePlayModes("{pas du json")).toEqual({ shuffle: false, repeat: "off" });
    expect(parsePlayModes('{"repeat":"souvent","shuffle":"oui"}')).toEqual({ shuffle: false, repeat: "off" });
  });

  it("aller-retour", () => {
    expect(parsePlayModes(serializePlayModes({ shuffle: true, repeat: "one" }))).toEqual({ shuffle: true, repeat: "one" });
  });
});

describe("un lancement retrouve les modes du précédent", () => {
  it("la répétition activée puis l'app quittée revient au lancement suivant", () => {
    const storage = memoryStorage();
    const first = newPlayer();
    const off = attachPlayModes(first, storage);
    first.playList(tracks, 0, "playlist:1");
    queueActions.cycleRepeat(first); // off → all
    queueActions.toggleShuffle(first);
    off();
    first.dispose();
    expect(JSON.parse(storage.map.get(OCTAVE_PLAY_MODES_KEY)!)).toEqual({ shuffle: true, repeat: "all" });

    const second = newPlayer();
    attachPlayModes(second, storage);
    expect(second.snapshot.get().queue).toMatchObject({ shuffle: true, repeat: "all" });
    // Le nouveau contexte lancé reprend les modes retenus.
    second.playList(tracks, 0, "album:2");
    expect(second.snapshot.get().queue).toMatchObject({ shuffle: true, repeat: "all" });
  });

  it("« Arrêter » (file vidée) ne les oublie pas", () => {
    const storage = memoryStorage({ [OCTAVE_PLAY_MODES_KEY]: '{"shuffle":false,"repeat":"one"}' });
    const player = newPlayer();
    attachPlayModes(player, storage);
    player.playList(tracks, 0);
    queueActions.stopAndClear(player);
    expect(player.snapshot.get().queue.repeat).toBe("one");
    expect(storage.setItem).not.toHaveBeenCalled();
  });

  it("une session reprise dans le même lancement garde ses propres modes", () => {
    const storage = memoryStorage({ [OCTAVE_PLAY_MODES_KEY]: '{"shuffle":false,"repeat":"off"}' });
    const player = newPlayer();
    attachPlayModes(player, storage);
    restorePlayback(player, { v: 1, tracks, cursor: 0, original: [0, 1, 2], shuffle: false, repeat: "all", contextId: null, positionMs: 0 });
    expect(player.snapshot.get().queue.repeat).toBe("all");
    expect(JSON.parse(storage.map.get(OCTAVE_PLAY_MODES_KEY)!)).toEqual({ shuffle: false, repeat: "all" });
  });

  it("un stockage refusé n'empêche rien", () => {
    const player = newPlayer();
    const storage = { getItem: () => { throw new Error("bloqué"); }, setItem: () => { throw new Error("plein"); } };
    attachPlayModes(player, storage);
    player.playList(tracks, 0);
    expect(() => queueActions.cycleRepeat(player)).not.toThrow();
    expect(player.snapshot.get().queue.repeat).toBe("all");
  });
});

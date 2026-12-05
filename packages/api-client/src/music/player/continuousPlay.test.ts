import { describe, expect, it, vi } from "vitest";
import type { MusicTrack, PlaybackSource } from "@tentacle-tv/shared/music";
import { OctavePlayer, PlaybackReporter, SourceCache, CONTINUOUS_MISSES_MAX, queueActions, upcoming, type SuggestionAsk } from "@tentacle-tv/shared/octave";
import { createFakeEngine, libraryTrack } from "@tentacle-tv/shared/octave/testing";
import { followQueueWithSuggestions, type SuggestionFetch } from "./continuousPlay";

/**
 * M-17 — la lecture continue : à l'approche de la fin de la file, 5 titres suggérés s'ajoutent (marqués), puis 5
 * autres ; jamais avec la répétition ; jamais de doublon ; sans réseau, la lecture s'arrête comme avant.
 */
const sourceOf = (key: string): PlaybackSource => ({ trackKey: key, url: `/s/${key}`, origin: "library", complete: true, sizeBytes: null, durationMs: 200_000, format: null, replayGain: null, expiresAt: null });
const flush = () => new Promise((r) => setTimeout(r, 0));
const tracksOf = (...ids: string[]) => ids.map((id) => libraryTrack(id));

function rig(fetch: SuggestionFetch, enabled = { on: true }) {
  const engine = createFakeEngine();
  const sources = new SourceCache({ library: async (id) => sourceOf(`jf:${id}`), external: async () => null, now: () => 0 });
  const reporter = new PlaybackReporter({ library: () => {}, externalPlayed: () => {}, now: () => 0 });
  const player = new OctavePlayer({ engine, sources, reporter, prefetchExternal: () => {} });
  const fetchSpy = vi.fn(fetch);
  const listeners = new Set<() => void>();
  const off = followQueueWithSuggestions(player, {
    enabled: () => enabled.on,
    subscribeEnabled: (l) => {
      listeners.add(l);
      return () => listeners.delete(l);
    },
    fetch: fetchSpy,
  });
  const toggle = (on: boolean) => {
    enabled.on = on;
    for (const l of listeners) l();
  };
  const upcomingKeys = () => upcoming(player.snapshot.get().queue).map((i) => i.track.key);
  return { engine, player, fetch: fetchSpy, off, toggle, upcomingKeys };
}

/** Un serveur qui rend `n` titres neufs (s1, s2…) en sautant ceux qu'on lui dit d'exclure. */
function server(n = 5): SuggestionFetch {
  let seq = 0;
  return async (ask: SuggestionAsk) => {
    const out: MusicTrack[] = [];
    while (out.length < Math.min(n, ask.count)) {
      seq += 1;
      const track = libraryTrack(`s${seq}`);
      if (!ask.exclude.includes(track.key)) out.push(track);
    }
    return out;
  };
}

async function playAndSound(r: ReturnType<typeof rig>, tracks: MusicTrack[], index = 0) {
  r.player.playList(tracks, index, "playlist:p1");
  await flush();
  r.engine.sound(0);
  await flush();
}

describe("lecture continue", () => {
  it("à l'avant-dernier titre, 5 suggestions marquées s'ajoutent, puis 5 autres à l'approche de leur fin", async () => {
    const r = rig(server());
    await playAndSound(r, tracksOf("a", "b", "c"));
    expect(r.fetch).not.toHaveBeenCalled();
    r.player.next();
    await flush();
    r.engine.sound(0);
    await flush();
    expect(r.fetch).toHaveBeenCalledTimes(1);
    expect(r.fetch.mock.calls[0]?.[0]).toMatchObject({ seeds: ["jf:a", "jf:b"], count: 5, playlistId: "p1" });
    expect(r.upcomingKeys()).toEqual(["jf:c", "jf:s1", "jf:s2", "jf:s3", "jf:s4", "jf:s5"]);
    expect(upcoming(r.player.snapshot.get().queue).filter((i) => i.suggested)).toHaveLength(5);
    // Le moteur connaît déjà le suivant (enchaînement sans blanc).
    for (let i = 0; i < 5; i++) {
      r.player.next();
      await flush();
      r.engine.sound(0);
      await flush();
    }
    expect(r.fetch).toHaveBeenCalledTimes(2);
    expect(r.fetch.mock.calls[1]?.[0].exclude).toEqual(expect.arrayContaining(["jf:a", "jf:s1", "jf:s5"]));
    expect(r.upcomingKeys()).toEqual(["jf:s5", "jf:s6", "jf:s7", "jf:s8", "jf:s9", "jf:s10"]);
    r.off();
  });

  it("répétition active : jamais de suggestion ; allumée après coup, les suggestions à venir s'en vont", async () => {
    const r = rig(server());
    r.player.playList(tracksOf("a"), 0, "album:1");
    queueActions.cycleRepeat(r.player); // tout répéter
    await flush();
    r.engine.sound(0);
    await flush();
    expect(r.fetch).not.toHaveBeenCalled();
    queueActions.cycleRepeat(r.player); // un titre
    queueActions.cycleRepeat(r.player); // coupée
    await flush();
    expect(r.fetch).toHaveBeenCalledTimes(1);
    expect(r.upcomingKeys()).toHaveLength(5);
    queueActions.cycleRepeat(r.player);
    expect(r.upcomingKeys()).toEqual([]);
    r.off();
  });

  it("réglage coupé : rien ; coupé après coup : les suggestions s'en vont", async () => {
    const r = rig(server(), { on: false });
    await playAndSound(r, tracksOf("a"));
    expect(r.fetch).not.toHaveBeenCalled();
    r.toggle(true);
    await flush();
    expect(r.upcomingKeys()).toHaveLength(5);
    r.toggle(false);
    expect(r.upcomingKeys()).toEqual([]);
    r.off();
  });

  it("sans réseau : rien ne s'ajoute, pas de boucle de requêtes, la file finit comme avant", async () => {
    const r = rig(async () => null);
    await playAndSound(r, tracksOf("a"));
    expect(r.fetch).toHaveBeenCalledTimes(1);
    r.engine.sound(1000);
    r.engine.sound(2000);
    await flush();
    expect(r.fetch).toHaveBeenCalledTimes(1);
    r.engine.emit({ type: "state", state: { ...r.engine.getState(), status: "ended" } });
    await flush();
    expect(r.player.snapshot.get().phase).toBe("ended");
    expect(r.fetch.mock.calls.length).toBeLessThanOrEqual(CONTINUOUS_MISSES_MAX);
    r.off();
  });

  it("le réseau revenu (porte rallumée) redemande sur le même titre", async () => {
    // Un paquet complet au retour : la file n'est plus près de sa fin, pas de 3e demande.
    const replies: Array<MusicTrack[] | null> = [null, tracksOf("s1", "s2", "s3", "s4", "s5")];
    const r = rig(async () => replies.shift() ?? null);
    await playAndSound(r, tracksOf("a"));
    expect(r.fetch).toHaveBeenCalledTimes(1);
    r.toggle(false);
    r.toggle(true);
    await flush();
    expect(r.fetch).toHaveBeenCalledTimes(2);
    expect(r.upcomingKeys()).toEqual(["jf:s1", "jf:s2", "jf:s3", "jf:s4", "jf:s5"]);
    r.off();
  });

  it("une requête qui échoue (exception) compte comme une panne", async () => {
    const r = rig(async () => {
      throw new Error("réseau");
    });
    await playAndSound(r, tracksOf("a"));
    await flush();
    expect(r.upcomingKeys()).toEqual([]);
    r.off();
  });

  it("la file finie AVANT la réponse : le premier titre suggéré démarre à l'arrivée", async () => {
    let release: (tracks: MusicTrack[]) => void = () => {};
    const r = rig(() => new Promise((resolve) => (release = resolve)));
    await playAndSound(r, tracksOf("a"));
    r.engine.emit({ type: "state", state: { ...r.engine.getState(), status: "ended" } });
    await flush();
    expect(r.player.snapshot.get().phase).toBe("ended");
    release(tracksOf("s1", "s2"));
    await flush();
    await flush();
    const snap = r.player.snapshot.get();
    expect(snap.current?.key).toBe("jf:s1");
    expect(snap.wantsPlay).toBe(true);
    r.off();
  });

  it("une réponse arrivée après un autre contexte lancé est ignorée", async () => {
    let release: (tracks: MusicTrack[]) => void = () => {};
    const r = rig(() => new Promise((resolve) => (release = resolve)));
    await playAndSound(r, tracksOf("a"));
    r.player.playList(tracksOf("x", "y", "z"), 0, "album:2");
    release(tracksOf("s1"));
    await flush();
    expect(r.upcomingKeys()).toEqual(["jf:y", "jf:z"]);
    r.off();
  });

  it("rien pendant l'ouverture du titre, ni pour une session en pause : seulement au premier son", async () => {
    const r = rig(server());
    r.player.playList(tracksOf("a"), 0);
    await flush();
    expect(r.fetch).not.toHaveBeenCalled();
    r.player.snapshot.update({ wantsPlay: false, phase: "paused" });
    expect(r.fetch).not.toHaveBeenCalled();
    r.engine.sound(0);
    await flush();
    expect(r.fetch).toHaveBeenCalledTimes(1);
    r.off();
  });
});

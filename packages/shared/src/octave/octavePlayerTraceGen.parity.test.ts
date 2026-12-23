/**
 * Parité du LECTEUR d'Octave avec le cœur Rust — des suites de pas TIRÉES AU
 * SORT (tirage reproductible) : gestes, nouvelles du moteur, sources qui
 * arrivent, manquent, refusent ou disent « réessaie plus tard », temps qui
 * passe. Chaque pas est choisi en regardant le lecteur (une source se sert
 * seulement si elle est demandée, le moteur ne parle que du titre qu'il tient) :
 * la suite reste plausible, et le rejeu côté cœur n'a que les pas à suivre.
 */
import { describe, expect, it, vi } from "vitest";
import { Recorder, type Answer, type Step } from "./octavePlayerTraceKit.parity.test";
import { seededRandom } from "./octaveParityKit.parity.test";

/** Une file où presque rien ne se lit : la suite « rude » y cherche les pannes en chaîne. */
const ROUGH_POOL = ["jf:1|l", "ext:1", "ext:2", "ext:3", "ext:4", "ext:9", "ext:10", "ext:5|y", "ext:7|n"] as const;
export const POOL = ["jf:1|l", "jf:2|l", "jf:3|l", "jf:4|l", "jf:5|l", "jf:6|l", "jf:7", "ext:1", "ext:2", "ext:3", "ext:4", "ext:5|y", "ext:6|u", "ext:7|n", "ext:8|k"] as const;
/** La clé d'un titre abrégé (« ext:3|y » → « ext:demo:3 »). */
export const keyOf = (spec: string) => (spec.startsWith("jf:") ? spec.split("|")[0] : `ext:demo:${spec.slice(4).split("|")[0]}`) as string;

/** `rough` : des sources qui manquent, refusent ou font attendre, et des titres qui finissent sans suivant prêt. */
export async function randomSuite(t: Recorder, rand: () => number, length: number, rough = false): Promise<void> {
  const pick = <T,>(list: readonly T[]) => list[Math.floor(rand() * list.length)] as T;
  const pool: readonly string[] = rough ? ROUGH_POOL : POOL;
  const some = (max: number) => Array.from({ length: 1 + Math.floor(rand() * max) }, () => pick(pool));
  const queue = () => t.player.snapshot.get().queue;
  const anyUid = () => (queue().items.length === 0 || rand() < 0.1 ? "q-absent" : pick(queue().items).uid);
  const upcomingUid = () => pick(queue().items.slice(Math.max(0, queue().cursor + 1)))?.uid ?? "q-absent";
  const state = (status: string, trackKey: string | null, positionMs = 0): Step => ({ engine: { type: "state", state: { status, trackKey, positionMs } } });

  const answer = (key: string): Answer => {
    const roll = rand();
    const source = { source: { ...(rand() < 0.1 ? { kept: true } : {}), ...(rand() < 0.12 ? { expiresIn: pick([5_000, 40_000]) } : {}), ...(rand() < 0.1 ? { durationMs: 200_000 } : {}) } };
    if (key.startsWith("jf:")) return roll < (rough ? 0.55 : 0.86) ? source : roll < 0.95 ? "none" : "error";
    if (roll < (rough ? 0.2 : 0.52)) return source;
    if (roll < (rough ? 0.56 : 0.66)) return "none";
    if (roll < (rough ? 0.78 : 0.82)) return { retryAfterMs: pick([0, 400, 3_000, 25_000]) };
    return roll < 0.95 ? { refused: pick(["region", "unavailable", "premium"]) } : "error";
  };

  const engine = async (current: string): Promise<void> => {
    if (rough && rand() < 0.3) return t.step(state("ended", current, 180_000));
    const roll = rand();
    if (roll < 0.4) return t.step(state("playing", current, Math.floor(rand() * 200_000)));
    if (roll < 0.48) return t.step(state("paused", current, Math.floor(rand() * 90_000)));
    if (roll < 0.54) return t.step(state("buffering", current, 4_000));
    if (roll < 0.58) return t.step(state("loading", current));
    if (roll < 0.66) return t.step(state("ended", current, 180_000));
    if (roll < 0.69) return t.step(state("error", current, 12));
    if (roll < 0.73) return t.step(state("playing", "jf:autre", 5));
    if (roll < 0.75) return t.step(state("idle", null));
    if (roll < 0.86) {
      // Un enchaînement sans blanc : le moteur l'annonce, puis dit son nouvel état.
      const to = t.engineNext ?? "jf:fantome";
      await t.step({ engine: { type: "advanced", fromKey: current, toKey: to } });
      return t.step(state("playing", to, 0));
    }
    if (roll < 0.91) return t.step({ engine: { type: "needSource", trackKey: pick([current, t.engineNext ?? current, "jf:fantome"]) } });
    if (roll < 0.94) return t.step({ engine: { type: "swapped", trackKey: current, origin: pick(["library", "plugin"]) } });
    return t.step({ engine: { type: "remote", command: pick(["play", "pause", "next", "previous", "play", "pause", "next", "stop"]) } });
  };

  /** Un titre d'extension de la file (ou un inconnu) entre dans la bibliothèque. */
  const resolved = (): Step => {
    const held = queue().items.filter((item) => item.track.external);
    const id = held.length > 0 && rand() < 0.85 ? (pick(held).track.external?.id as string) : "absent";
    return { resolved: { pluginId: "demo", externalId: id, jellyfinId: `r${id}`, recording: `rec-${id}`, track: rand() < 0.6 ? `jf:r${id}|l` : null } };
  };

  const gesture = (): Step => {
    const roll = rand() * 100;
    const queueStep = (type: string, extra: Record<string, unknown> = {}): Step => ({ do: "queue", gesture: { type, ...extra } });
    if (roll < 14) {
      const tracks = some(rough ? 10 : 7);
      const contextId = pick([undefined, "album:1", "playlist:p2"]);
      return { do: "playList", tracks, index: rand() < 0.08 ? pick([-1, tracks.length]) : Math.floor(rand() * tracks.length), ...(contextId ? { contextId } : {}) };
    }
    if (roll < 17) return { do: "playShuffled", tracks: some(6), contextId: "album:2" };
    if (roll < 25) return { do: "toggle" };
    if (roll < 29) return { do: "pause" };
    if (roll < 35) return { do: "resume" };
    if (roll < 44) return { do: "next" };
    if (roll < 50) return { do: "previous" };
    if (roll < 55) return { do: "seek", positionMs: pick([0, 1_000, 90_000, -50]) };
    if (roll < 59) return { do: "setVolume", volume: pick([0, 0.25, 0.5, 1, 1.75, -1]) };
    if (roll < 62) return { do: "toggleMute" };
    if (roll < 63.5) return { do: "stop" };
    if (roll < 65) return { do: "clear" };
    if (roll < 68) return { do: "retry" };
    if (roll < 72) return queueStep("cycleRepeat");
    if (roll < 76) return queueStep("setShuffle", { on: rand() < 0.5 });
    if (roll < 80) return queueStep("playNext", { tracks: some(3) });
    if (roll < 84) return queueStep("enqueue", { tracks: some(3) });
    if (roll < 86) return queueStep("clearUserQueue");
    if (roll < 89) return queueStep("remove", { uid: anyUid() });
    if (roll < 91) return queueStep("move", { uid: upcomingUid(), toIndex: Math.floor(rand() * 6) - 1 });
    if (roll < 93.5) return queueStep("jumpTo", { uid: anyUid() });
    if (roll < 94.5) return queueStep("followWith", { uid: queue().items[queue().cursor]?.uid ?? "q-absent", tracks: some(4), contextId: "radio:1" });
    if (roll < 95.5) return queueStep("extendWith", { contextId: pick(["radio:1", "album:1"]), tracks: some(4) });
    if (roll < 96.5) return queueStep("patchTracks", { key: keyOf(pick(POOL)), patch: { favorite: rand() < 0.5 } });
    if (roll < 98.5) return { do: "prefetch", tracks: some(3), intent: pick(["press", "next", "hover", "results"]) };
    if (roll < 99.3) return { do: "kept", sources: rand() < 0.3 ? {} : { [keyOf(pick(POOL))]: {} } };
    const tracks = some(5);
    return { restore: { v: 1, tracks, cursor: Math.floor(rand() * tracks.length), shuffle: rand() < 0.3, repeat: pick(["off", "all", "one"]), contextId: "album:9", positionMs: pick([0, 42_000, 500_000]) }, reviveSeq: 0 };
  };

  for (let i = 0; i < length; i += 1) {
    const roll = rand();
    if (t.waiting.length > 0 && roll < 0.36) {
      const key = pick(t.waiting).key;
      await t.step({ resolve: key, with: answer(key) });
    } else if (t.engineCurrent && roll < 0.64) await engine(t.engineCurrent);
    else if (roll > 0.975) await t.step(resolved());
    else if (roll < (rough ? 0.8 : 0.71)) await t.step({ advance: pick([1, 250, 800, 1_500, 4_000, 10_000, 16_000]) });
    else await t.step(gesture());
  }
}

describe("suites tirées au sort du lecteur d'Octave", () => {
  it("la même amorce donne la même suite, et la même trace", async () => {
    vi.useFakeTimers({ now: 0 });
    const runs = [];
    for (let run = 0; run < 2; run += 1) {
      const t = new Recorder([0.2, 0.9, 0.4]);
      await randomSuite(t, seededRandom(7), 40);
      const { input, expected } = t.close();
      // Les `uid` sortent d'un compteur du module : deux passages se comparent ramenés à leur départ, et par ce
      // qui ne porte pas d'`uid` (les ordres au moteur, les sources demandées).
      const steps = JSON.stringify(input.steps).replace(/"uid":"q([0-9a-z]+)"/g, (_, uid: string) => `"uid":"q+${Number.parseInt(uid, 36) - input.uidSeq}"`);
      runs.push(JSON.stringify([steps, expected.map((out) => [out.engine, out.asked, out.reports])]));
    }
    vi.useRealTimers();
    expect(runs[0]?.length).toBeGreaterThan(2_000);
    expect(runs[1]).toBe(runs[0]);
  });
});

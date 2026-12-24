/**
 * Parité du LECTEUR d'Octave avec le cœur Rust
 * (`core/crates/tentacle-core/src/octave/player/`) — la TRACE d'`OctavePlayer`
 * sur des suites de pas, rejouée par le lecteur du cœur, ordre pour ordre :
 * `core/parity/octave/player-trace.cases.json`.
 *
 * Les scénarios écrits à la main visent chacun une règle ; les suites tirées au
 * sort (`octavePlayerTraceGen`) cherchent ce qu'on n'a pas pensé à écrire.
 */
import { beforeAll, describe, vi } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { Recorder, type SourceSpec, type Step, type StepOut, type TraceInput } from "./octavePlayerTraceKit.parity.test";
import { randomSuite } from "./octavePlayerTraceGen.parity.test";
import { seededRandom, type TrackSpec } from "./octaveParityKit.parity.test";

type Scenario = Step[] | ((t: Recorder) => Promise<void>);

const play = (tracks: TrackSpec[], index = 0, contextId?: string): Step => ({ do: "playList", tracks, index, ...(contextId ? { contextId } : {}) });
const st = (status: string, trackKey: string | null, positionMs = 0, more: Record<string, unknown> = {}): Step => ({ engine: { type: "state", state: { status, trackKey, positionMs, ...more } } });
const sound = (trackKey: string, positionMs = 0): Step => st("playing", trackKey, positionMs);
const advanced = (fromKey: string, toKey: string): Step => ({ engine: { type: "advanced", fromKey, toKey } });
const remote = (command: string): Step => ({ engine: { type: "remote", command } });
const ok = (key: string, source: SourceSpec = {}): Step => ({ resolve: key, with: { source } });
const none = (key: string): Step => ({ resolve: key, with: "none" });
const later = (key: string, retryAfterMs: number): Step => ({ resolve: key, with: { retryAfterMs } });
const refused = (key: string, reason = "region"): Step => ({ resolve: key, with: { refused: reason } });
const wait = (advance: number): Step => ({ advance });
/** Le titre `externalId` de l'extension a son élément Jellyfin (`track` : celui que l'évènement porte, ou aucun). */
const entered = (externalId: string, track: string | null, pluginId = "demo"): Step => ({ resolved: { pluginId, externalId, jellyfinId: `r${externalId}`, recording: `rec-${externalId}`, track } });
const act = (name: string, more: Record<string, unknown> = {}): Step => ({ do: name, ...more });
const q = (type: string, more: Record<string, unknown> = {}): Step => ({ do: "queue", gesture: { type, ...more } });
const ABC: TrackSpec[] = ["jf:a|l", "jf:b|l", "jf:c|l"];
const E = (id: string | number) => `ext:demo:${id}`;
/** Un album en cours de lecture : le premier titre sonne, le suivant est donné au moteur. */
const PLAYING: Step[] = [play(ABC, 0, "album:1"), ok("jf:a"), sound("jf:a", 1_200), ok("jf:b")];

const SCENARIOS: Record<string, Scenario> = {
  "clic, source, son, progression, enchaînement sans blanc, fin de file": [
    ...PLAYING, wait(16_000), sound("jf:a", 17_200), advanced("jf:a", "jf:b"), sound("jf:b"), none("jf:c"),
    st("ended", "jf:b", 180_000), none("jf:c"), wait(1_500), act("resume"), ok("jf:c"), sound("jf:c"), st("ended", "jf:c", 180_000), act("resume"),
  ],
  "une source qui tarde se dit, puis l'avis s'efface": [play(ABC), wait(799), wait(1), wait(5_000), ok("jf:a"), sound("jf:a")],
  "un autre titre choisi pendant l'attente : l'ancien ne part plus": [play(ABC), play(ABC, 1), ok("jf:a"), wait(900), ok("jf:b"), sound("jf:b"), ok("jf:c")],
  "pause avant la source : le moteur reçoit le titre, puis la pause": [play(ABC), act("pause"), ok("jf:a"), st("paused", "jf:a"), act("toggle"), sound("jf:a")],
  "un titre choisi sans source reste là ; « Lecture » le redemande de zéro": [
    play(["ext:1", "jf:b|l"]), none(E(1)), wait(2_000), act("resume"), ok(E(1)), sound(E(1), 10), ok("jf:b"),
  ],
  "des titres sans source d'affilée : deux passages, puis l'arrêt": [
    play(["jf:a|l", "ext:1", "ext:2", "ext:3", "ext:4"]), ok("jf:a"), sound("jf:a"), none(E(1)), st("ended", "jf:a", 180_000),
    none(E(1)), wait(1_499), wait(1), none(E(2)), wait(1_500), none(E(3)), wait(5_000), act("next"), ok(E(4)), sound(E(4)),
  ],
  "une source qui manque, puis un son : la série d'échecs repart": [
    play(["jf:a|l", "ext:1", "jf:c|l", "ext:2", "ext:3", "ext:4", "ext:5"]), ok("jf:a"), sound("jf:a"), none(E(1)), st("ended", "jf:a", 180_000), none(E(1)),
    wait(1_500), ok("jf:c"), sound("jf:c"), none(E(2)), st("ended", "jf:c", 180_000), none(E(2)), wait(1_500), none(E(3)), wait(1_500), none(E(4)), wait(1_500),
  ],
  "« réessaie plus tard » : trois nouveaux essais pour un titre choisi": [
    play(["ext:1"]), later(E(1), 3_000), wait(2_999), wait(1), later(E(1), 25_000), wait(9_999), wait(1), later(E(1), 0), later(E(1), 500), wait(500),
  ],
  "« réessaie plus tard » : un seul nouvel essai pour un titre enchaîné, puis la source": [
    play(["jf:a|l", "ext:1", "ext:2"]), ok("jf:a"), sound("jf:a"), later(E(1), 400), st("ended", "jf:a", 180_000), later(E(1), 400), wait(400), ok(E(1)), sound(E(1)),
  ],
  "« réessaie plus tard », et l'utilisateur change de titre pendant l'attente": [play(["ext:1", "jf:b|l"]), later(E(1), 3_000), act("next"), wait(3_000), ok("jf:b")],
  "la source refuse le titre choisi : grisé, dit, et la file passe au lisible suivant": [
    play(["ext:1", "ext:2|u", "ext:3"]), refused(E(1)), ok(E(3)), sound(E(3)), act("previous"), act("previous"),
  ],
  "le suivant refusé par la source : la file en annonce un autre": [
    play(["jf:a|l", "ext:1", "ext:2", "jf:d|l"]), ok("jf:a"), sound("jf:a"), refused(E(1), "premium"), refused(E(2), "unavailable"), ok("jf:d"), advanced("jf:a", "jf:d"), sound("jf:d"),
  ],
  "un refus sur un titre enchaîné ne se dit pas à l'utilisateur": [
    play(["jf:a|l", "ext:1", "jf:c|l"]), ok("jf:a"), sound("jf:a"), none(E(1)), st("ended", "jf:a", 180_000), refused(E(1)), ok("jf:c"),
  ],
  "précédent : au début s'il a déjà joué, sinon le titre d'avant": [
    ...PLAYING, act("next"), sound("jf:b", 3_001), ok("jf:c"), act("previous"), sound("jf:b", 3_000), act("previous"), sound("jf:a", 2_500), act("previous"),
    act("next"), sound("jf:b", 900), act("previous"), sound("jf:a"), act("previous"),
  ],
  "volume, muet : bornes et retour du son": [
    act("setVolume", { volume: 0.5 }), act("toggleMute"), act("setVolume", { volume: 0.25 }), act("toggleMute"), act("setVolume", { volume: 0 }),
    act("toggleMute"), act("setVolume", { volume: 0 }), act("setVolume", { volume: 1.75 }), act("setVolume", { volume: -1 }),
  ],
  "arrêter garde la file, « Arrêter » la vide ; aléatoire et répétition restent": [
    q("setShuffle", { on: true }), q("cycleRepeat"), ...PLAYING, act("stop"), act("resume"), act("next"), sound("jf:b"), act("clear"), act("resume"), play(["jf:z|l"]),
  ],
  "répéter la file : la fin revient au début ; répéter ce titre : il rejoue": [
    q("cycleRepeat"), play(["jf:a|l", "jf:b|l"], 1), ok("jf:b"), sound("jf:b"), ok("jf:a"), advanced("jf:b", "jf:a"), sound("jf:a"),
    q("cycleRepeat"), st("ended", "jf:a", 180_000), sound("jf:a"), act("next"),
  ],
  "une session reprise en pause : la position suit le curseur, « Lecture » démarre là": [
    { restore: { v: 1, tracks: ABC, cursor: 1, shuffle: false, repeat: "off", contextId: "album:1", positionMs: 42_000 }, reviveSeq: 0 },
    act("seek", { positionMs: 60_000 }), q("enqueue", { tracks: ["jf:z|l"] }), act("resume"), ok("jf:b"), sound("jf:b", 60_000), ok("jf:z"),
  ],
  "une reprise n'écrase pas ce qui joue ; une position au-delà de la durée repart de zéro": [
    { restore: { v: 1, tracks: ABC, cursor: 0, shuffle: true, repeat: "all", contextId: null, positionMs: 500_000 }, reviveSeq: 0 },
    act("toggle"), ok("jf:a"), { restore: { v: 1, tracks: ["jf:y|l"], cursor: 0, shuffle: false, repeat: "off", contextId: null, positionMs: 5 }, reviveSeq: 0 },
  ],
  "le moteur a perdu le titre pendant l'absence : « Lecture » le lui redonne à sa position": [
    ...PLAYING, sound("jf:a", 33_000), act("pause"), st("idle", null), act("resume"), sound("jf:a", 33_000), act("pause"), st("paused", "jf:a", 33_500), act("resume"),
  ],
  "le moteur redemande une source : le cache l'oublie, la nouvelle bascule à chaud": [
    ...PLAYING, { engine: { type: "needSource", trackKey: "jf:a" } }, ok("jf:a", { kept: true }), { engine: { type: "needSource", trackKey: "jf:b" } }, ok("jf:b", { kept: true }),
    { engine: { type: "needSource", trackKey: "jf:fantome" } }, { engine: { type: "swapped", trackKey: "jf:a", origin: "plugin" } }, advanced("jf:a", "jf:b"), sound("jf:b"),
  ],
  "les contrôles du système font les gestes de la barre": [
    ...PLAYING, remote("pause"), st("paused", "jf:a", 5_000), remote("play"), remote("next"), sound("jf:b", 4_000), ok("jf:c"), remote("previous"), remote("previous"), remote("stop"),
  ],
  "une copie gardée passe avant tout, et le lecteur le dit": [
    act("kept", { sources: { "jf:b": {}, [E(9)]: {} } }), play(["jf:a|l", "jf:b|l", "ext:9|u"]), ok("jf:a"), sound("jf:a"), advanced("jf:a", "jf:b"), sound("jf:b"),
    act("kept", { sources: {} }), act("next"), act("previous"),
  ],
  "une source expirée se redemande": [
    act("prefetch", { tracks: ["jf:a|l", "jf:b|l"], intent: "press" }), ok("jf:a", { expiresIn: 5_000 }), ok("jf:b", { expiresIn: 60_000 }), play(ABC, 1), sound("jf:b"), ok("jf:c"),
    wait(51_000), act("previous"), ok("jf:a"), act("next"),
  ],
  "l'anticipation prépare les sources, jamais celle d'un titre qu'on sait illisible": [
    act("prefetch", { tracks: ["ext:1", "ext:2|u", "jf:a|l"], intent: "hover" }), act("prefetch", { tracks: ["ext:1", "ext:2|u"], intent: "press" }),
    act("prefetch", { tracks: ["ext:2|u", "ext:3|n"], intent: "press" }), act("prefetch", { tracks: ["jf:a|l", "ext:1"], intent: "next" }), act("prefetch", { tracks: ["ext:4"], intent: "view" }),
    ok(E(1)), play(["ext:1", "jf:a|l"]), ok("jf:a"), sound(E(1)),
  ],
  "le suivant qu'on préchargeait devient le titre choisi : redemandé comme un geste": [
    play(["jf:a|l", "ext:1", "ext:2"]), ok("jf:a"), sound("jf:a"), act("next"), ok(E(1)), ok(E(1)), sound(E(1)), ok(E(2)),
  ],
  "une erreur du moteur se dit ; « Lecture » redemande le titre": [...PLAYING, st("error", "jf:a", 9_000), act("resume"), ok("jf:a"), sound("jf:a")],
  "l'état d'un autre titre, ou d'aucun, ne touche pas la barre": [
    ...PLAYING, sound("jf:autre", 5), st("paused", null, 7), st("buffering", "jf:a", 2_000), st("loading", "jf:a"), advanced("jf:a", "jf:fantome"), advanced("jf:a", "jf:b"),
  ],
  "un titre d'extension écouté au bout se dit à l'extension, pas un titre quitté tôt": [
    play([trackWithDuration("1"), trackWithDuration("2"), "jf:c|l"]), ok(E(1)), sound(E(1), 100), ok(E(2)), sound(E(1), 95_000), act("next"),
    sound(E(2), 5_000), ok("jf:c"), advanced(E(2), "jf:c"), sound("jf:c"),
  ],
  "le moteur dit la durée et le format : ils priment sur ceux du titre": [
    play(ABC), ok("jf:a", { durationMs: 200_000, format: { codec: "flac" } }), st("playing", "jf:a", 10, { durationMs: 201_000, format: { codec: "opus", bitrate: 160_000 } }), st("paused", "jf:a", 20),
  ],
  "un titre hors bibliothèque entre dans la bibliothèque : la file le prend, le moteur bascule à chaud": [
    play(["ext:1", "ext:2", "ext:1", "jf:c|l"]), ok(E(1)), sound(E(1), 5_000), ok(E(2)), entered("2", "jf:r2|l"), ok("jf:r2", { kept: true }),
    entered("1", null), ok("jf:r1", { format: { codec: "flac" } }), entered("1", null, "autre"), entered("9", "jf:r9|l"),
    advanced(E(1), E(2)), sound(E(2), 10), act("next"), sound("jf:r1"), act("next"), ok("jf:c"),
  ],
  "un titre résolu que le moteur ne tient pas : la file seule change": [
    play(["jf:a|l", "ext:1", "ext:2"]), entered("2", "jf:r2|l"), ok("jf:a"), sound("jf:a"), ok(E(1)), entered("2", null), act("next"), sound(E(1)), ok("jf:r2"),
  ],
  "« Lire ensuite » et la file d'attente, sans rien en cours puis en cours": [
    q("enqueue", { tracks: ["jf:a|l", "jf:b|l"] }), ok("jf:a"), sound("jf:a"), ok("jf:b"), q("playNext", { tracks: ["ext:1"] }), ok(E(1)), q("enqueue", { tracks: ["jf:z|l"] }),
    q("clearUserQueue"), act("clear"), q("playNext", { tracks: ["jf:c|l"] }), ok("jf:c"),
  ],
  "« Aléatoire » d'une tête de liste, puis l'aléatoire coupé": [
    act("playShuffled", { tracks: ["jf:a|l", "jf:b|l", "jf:c|l", "jf:d|l"], contextId: "album:1" }), act("playShuffled", { tracks: [], contextId: "album:2" }),
    q("setShuffle", { on: true }), q("setShuffle", { on: false }), q("cycleRepeat"), q("cycleRepeat"), q("cycleRepeat"),
  ],
  "les gestes sur la file redisent le suivant au moteur": async (t) => {
    for (const step of [...PLAYING, q("enqueue", { tracks: ["jf:x|l", "ext:6|u", "jf:y|l"] })]) await t.step(step);
    const uid = (key: string) => t.player.snapshot.get().queue.items.find((item) => item.track.key === key)?.uid ?? "q-absent";
    await t.step(q("move", { uid: uid("jf:y"), toIndex: 0 }));
    await t.step(ok("jf:y"));
    await t.step(q("remove", { uid: uid("jf:y") }));
    await t.step(ok("jf:x"));
    await t.step(q("jumpTo", { uid: uid(E(6)) }));
    await t.step(q("patchTracks", { key: "jf:a", patch: { favorite: true } }));
    await t.step(q("patchTracks", { key: "jf:a", patch: { favorite: true } }));
    await t.step(q("followWith", { uid: uid("jf:a"), tracks: ["ext:1", "ext:2"], contextId: "radio:1" }));
    await t.step(q("extendWith", { contextId: "radio:1", tracks: ["ext:2", "ext:3"] }));
    await t.step(q("jumpTo", { uid: uid("jf:c") }));
    await t.step(q("jumpTo", { uid: uid(E(3)) }));
    await t.step(q("remove", { uid: "q-absent" }));
  },
};

/** Un titre d'extension qui dit sa durée (les titres abrégés d'extension n'en ont pas). */
function trackWithDuration(id: string): TrackSpec {
  return { key: `ext:demo:${id}`, jellyfinId: null, external: { pluginId: "demo", id }, title: id, artists: [], durationMs: 100_000 } as unknown as TrackSpec;
}

/** Les suites tirées au sort : (amorce, longueur) ; une sur trois est « rude » (pannes en chaîne). */
const RANDOM: [number, number][] = Array.from({ length: 48 }, (_, i) => [1_000 + i, i % 6 === 5 ? 90 : 44]);
/** Un moteur qui naît à un autre volume, coupé : le lecteur le reprend. */
const QUIET = { volume: 0.4, muted: true };

const INPUTS: ParityInput<TraceInput>[] = [];
const traces = new Map<TraceInput, StepOut[]>();

describe("lecteur d'Octave — parité de la trace", () => {
  beforeAll(async () => {
    vi.useFakeTimers({ now: 0 });
    const record = async (name: string, draws: number[], drive: (t: Recorder) => Promise<void>, engine?: typeof QUIET) => {
      const t = new Recorder(draws, engine);
      // Un scénario mal écrit (une source servie sans être demandée) se nomme, avec ce qui venait de sortir.
      await drive(t).catch((error: Error) => {
        throw new Error(`« ${name} », pas n° ${t.steps.length} : ${error.message}\n${JSON.stringify(t.out.slice(-3))}`);
      });
      const { input, expected } = t.close();
      INPUTS.push({ name, input });
      traces.set(input, expected);
    };
    for (const [name, scenario] of Object.entries(SCENARIOS)) {
      const drive = async (t: Recorder) => {
        if (typeof scenario === "function") return scenario(t);
        for (const step of scenario) await t.step(step);
      };
      await record(name, [0.62, 0.1, 0.9, 0.35], drive, name.startsWith("volume") ? QUIET : undefined);
    }
    for (const [seed, length] of RANDOM) {
      const rand = seededRandom(seed);
      const draws = Array.from({ length: 5 }, () => rand());
      const rough = seed % 3 === 2;
      await record(`suite tirée au sort n° ${seed}${rough ? " (rude)" : ""}`, draws, (t) => randomSuite(t, rand, length, rough), seed % 4 === 1 ? QUIET : undefined);
    }
    vi.useRealTimers();
  });

  parityCases("octave/player-trace.cases.json", INPUTS, (input) => traces.get(input) as StepOut[]);
});

/**
 * Parité du MOTEUR DE SYNCHRONISATION avec le cœur Rust
 * (`core/crates/tentacle-core/src/watch_together/engine/`) — et la mesure de
 * référence du banc de précision.
 *
 * Deux clients — le VRAI moteur (`useGroupSyncEngine`, ses vraies minuteries,
 * sa vraie horloge), des horloges murales décalées, un réseau à gigue, des
 * lecteurs à latences — jouent des scénarios face à la doublure du serveur de
 * salle. Pour chaque client, la TRACE est consignée : tout ce qui entre dans
 * le moteur, chaque lecture et chaque commande qu'il adresse au lecteur, tout
 * ce qu'il envoie. Le moteur Rust rejoue les mêmes entrées et doit produire,
 * au pas près, les mêmes lectures, les mêmes commandes et les mêmes messages.
 * L'ÉCART entre les deux lecteurs (positions vraies) est mesuré en même
 * temps : c'est « le moteur actuel », contre lequel le banc de précision du
 * cœur se compare, dans les deux transports.
 *
 * Cas communs : `core/parity/watch_together/engine_trace.cases.json`.
 */
import { beforeAll, describe, vi } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { WsClientMessage, WsServerMessage, WtClientMessage } from "@tentacle-tv/shared";
import { ClientRig, installWorld, uninstallWorld, worldNow, type ClientSpec } from "./engineRig.parity.test";
import { prng } from "./simPlayer.parity.test";
import { SimRoomServer } from "./simServer.parity.test";

const T0 = 1_794_000_000_000;
const ITEM = "item-a";
const START_S = 600;

interface NetSpec { baseMs: number; jitterMs: number }
type Gesture =
  | "pause" | "play" | "seek" | "stall" | "glitch" | "socket"
  /** Le lecteur repart seul ; la reprise du lanceur est connue ; erreur fatale ; refus ; refus d'un autre ; le prochain `wt:play` se perd. */
  | "selfStart" | "claim" | "fatal" | "dismissAutoNext" | "dismissSkip" | "remoteDismiss" | "dropPlay"
  /** Le prochain évènement « lecture » du lecteur se perd ; il joue pendant qu'il cale ; la salle saute de `arg` s sans barrière. */
  | "mutePlaying" | "stallMoving" | "roomJump"
  /** La position du lecteur saute de `arg` s toutes les 25 ms pendant 700 ms (une source qui se recharge). */
  | "glitchBurst";
interface Scenario {
  seed: number;
  durationMs: number;
  clients: Array<ClientSpec & { net: NetSpec; mountAtMs: number }>;
  script: Array<{ atMs: number; who: 0 | 1; gesture: Gesture; arg?: number }>;
}
interface Result {
  devices: string[];
  traces: string[][];
  /** Écart A − B (dixièmes de ms) toutes les 250 ms, `null` quand l'un des deux ne joue pas. */
  gap: { samples: Array<number | null>; maxMs: number; settledMaxMs: number; settledMeanMs: number };
}

const fine = { precision: "fine" as const, autoplay: false };
const A = (over: Partial<ClientSpec["player"]> = {}): Scenario["clients"][number] => ({
  userId: "u1", clockOffsetMs: 1_250, seed: 4_211, mountAtMs: 100, net: { baseMs: 12, jitterMs: 25 },
  player: { ...fine, loadMs: 900, playLatencyMs: 60, seekLatencyMs: 180, rateSkew: 0.0004, ...over },
});
const B = (over: Partial<ClientSpec["player"]> = {}): Scenario["clients"][number] => ({
  userId: "u2", clockOffsetMs: -830, seed: 977, mountAtMs: 400, net: { baseMs: 35, jitterMs: 60 },
  player: { ...fine, autoplay: true, loadMs: 1_600, playLatencyMs: 110, seekLatencyMs: 320, rateSkew: -0.0003, ...over },
});

const SCENARIOS: ParityInput<Scenario>[] = [
  { name: "arrivée des deux lecteurs, reprise planifiée, régime établi", input: { seed: 11, durationMs: 26_000, clients: [A(), B()], script: [] } },
  {
    name: "gestes : pause, lecture demandée, seek, sauts rapides, lecteur qui cale",
    input: {
      seed: 23, durationMs: 40_000, clients: [A(), B()],
      script: [
        { atMs: 6_000, who: 0, gesture: "pause" }, { atMs: 9_000, who: 1, gesture: "play" },
        { atMs: 15_000, who: 0, gesture: "seek", arg: 720 },
        { atMs: 22_000, who: 1, gesture: "seek", arg: 760 }, { atMs: 22_180, who: 1, gesture: "seek", arg: 790 },
        { atMs: 22_390, who: 1, gesture: "seek", arg: 820 }, { atMs: 22_560, who: 1, gesture: "seek", arg: 850 },
        { atMs: 30_000, who: 1, gesture: "stall", arg: 1_500 },
        { atMs: 35_000, who: 0, gesture: "pause" }, { atMs: 35_400, who: 0, gesture: "play" },
      ],
    },
  },
  {
    name: "lecteurs fins : accrocs autour du seuil d'engagement de la dérive",
    input: {
      seed: 41, durationMs: 40_000, clients: [A({ rateSkew: 0 }), B({ rateSkew: 0, autoplay: false })],
      script: [
        { atMs: 9_000, who: 0, gesture: "glitch", arg: 0.037 }, { atMs: 15_000, who: 0, gesture: "glitch", arg: -0.037 },
        { atMs: 21_000, who: 0, gesture: "glitch", arg: 0.041 }, { atMs: 27_000, who: 1, gesture: "glitch", arg: -0.041 },
        { atMs: 33_000, who: 0, gesture: "glitch", arg: 0.034 }, { atMs: 36_000, who: 1, gesture: "glitch", arg: 0.046 },
      ],
    },
  },
  {
    name: "écho de pause lent, lecteur qui repart seul, lecture demandée sans réponse, refus, erreur fatale",
    input: {
      seed: 53, durationMs: 34_000, clients: [A(), B({ echoDelayMs: 250, autoplay: false })],
      script: [
        { atMs: 6_000, who: 0, gesture: "pause" }, { atMs: 8_000, who: 1, gesture: "selfStart" },
        { atMs: 14_000, who: 0, gesture: "pause" }, { atMs: 16_000, who: 1, gesture: "dropPlay" }, { atMs: 16_001, who: 1, gesture: "play" },
        { atMs: 22_000, who: 0, gesture: "play" }, { atMs: 26_000, who: 0, gesture: "remoteDismiss" },
        { atMs: 27_000, who: 1, gesture: "dismissAutoNext" }, { atMs: 28_000, who: 1, gesture: "dismissSkip" },
        { atMs: 30_000, who: 1, gesture: "fatal" },
      ],
    },
  },
  {
    name: "lancement d'un autre titre pour le groupe, et un lecteur prêt loin de la salle",
    input: {
      seed: 67, durationMs: 22_000,
      clients: [
        { ...A(), itemId: "item-b", startSeconds: 42 },
        { ...B({ autoplay: false }), itemId: "item-b", startSeconds: 0, mountAtMs: 3_000 },
      ],
      script: [{ atMs: 2_000, who: 0, gesture: "claim", arg: 42 }],
    },
  },
  {
    name: "réseau lent : écho d'un seek plus ancien, latences de démarrage inégales, lecture planifiée muette",
    input: {
      seed: 71, durationMs: 36_000,
      clients: [
        { ...A({ playLatencies: [40, 220, 90, 150] }), net: { baseMs: 260, jitterMs: 40 } },
        B({ autoplay: false, playLatencies: [180, 60, 250] }),
      ],
      script: [
        { atMs: 7_000, who: 0, gesture: "seek", arg: 900 }, { atMs: 7_420, who: 0, gesture: "seek", arg: 960 },
        { atMs: 14_000, who: 1, gesture: "pause" }, { atMs: 15_000, who: 1, gesture: "mutePlaying" }, { atMs: 15_001, who: 0, gesture: "play" },
        { atMs: 22_000, who: 0, gesture: "pause" }, { atMs: 24_000, who: 1, gesture: "play" },
        { atMs: 29_000, who: 1, gesture: "pause" }, { atMs: 31_000, who: 0, gesture: "play" },
      ],
    },
  },
  {
    name: "saut de la salle sans barrière, lecteur qui bouge pendant une barrière, lecteur qui joue en chargeant",
    input: {
      seed: 83, durationMs: 38_000,
      clients: [A(), B({ precision: "coarse", autoplay: false, seekLatencyMs: 400 })],
      script: [
        { atMs: 7_000, who: 0, gesture: "roomJump", arg: 2 }, { atMs: 11_000, who: 0, gesture: "roomJump", arg: -1.6 },
        { atMs: 15_000, who: 1, gesture: "glitch", arg: 0.3 }, { atMs: 15_050, who: 0, gesture: "seek", arg: 1_200 },
        { atMs: 15_700, who: 1, gesture: "selfStart" }, { atMs: 16_100, who: 1, gesture: "selfStart" }, { atMs: 16_500, who: 1, gesture: "selfStart" },
        { atMs: 24_000, who: 1, gesture: "stallMoving", arg: 2_500 },
        { atMs: 31_000, who: 0, gesture: "seek", arg: 1_500 }, { atMs: 31_600, who: 1, gesture: "glitch", arg: 0.3 },
      ],
    },
  },
  {
    name: "barrière tenue ouverte : la position d'un lecteur saute pendant qu'il se cale",
    input: {
      seed: 97, durationMs: 22_000, clients: [A(), B({ autoplay: false })],
      script: [
        { atMs: 8_000, who: 1, gesture: "seek", arg: 1_800 }, { atMs: 8_480, who: 0, gesture: "glitchBurst", arg: 0.5 },
        { atMs: 15_000, who: 0, gesture: "seek", arg: 2_400 }, { atMs: 15_330, who: 1, gesture: "glitchBurst", arg: -0.4 },
      ],
    },
  },
  {
    name: "lecteur à position extrapolée sans méthodes facultatives, coupure du canal, accrocs",
    input: {
      seed: 37, durationMs: 40_000,
      clients: [A(), B({ precision: "coarse", bare: true, rateSkew: 0.002, seekLatencyMs: 700 })],
      script: [
        { atMs: 9_000, who: 1, gesture: "socket", arg: 0 }, { atMs: 12_000, who: 1, gesture: "socket", arg: 1 },
        { atMs: 19_000, who: 1, gesture: "glitch", arg: -4 }, { atMs: 27_000, who: 0, gesture: "glitch", arg: 0.6 },
        { atMs: 33_000, who: 1, gesture: "stall", arg: 800 },
      ],
    },
  },
];

async function play(scenario: Scenario): Promise<Result> {
  installWorld(T0);
  const rand = prng(scenario.seed);
  const server = new SimRoomServer(ITEM, scenario.clients.map((c) => c.userId), START_S * 10_000_000, T0);
  const queue: Array<{ at: number; seq: number; run: () => void }> = [];
  const lastArrival = new Map<string, number>();
  let seq = 0;
  /** Achemine un message : latence + gigue, sans jamais doubler le précédent du même sens. */
  const post = (lane: string, net: NetSpec, run: () => void) => {
    const at = Math.max(worldNow() + net.baseMs + Math.floor(rand() * (net.jitterMs + 1)), lastArrival.get(lane) ?? 0);
    lastArrival.set(lane, at);
    queue.push({ at, seq: seq++, run });
  };
  const rigs: ClientRig[] = [];
  const mounted = new Set<ClientRig>();
  const netOf = (rig: ClientRig) => scenario.clients[rigs.indexOf(rig)].net;
  const down = (rig: ClientRig, message: WsServerMessage) => post(`down:${rig.spec.userId}`, netOf(rig), () => rig.deliver(message));
  const dropNextPlay = new Set<ClientRig>();
  const uplink = (rig: ClientRig, message: WsClientMessage | { type: "ping"; t: number }) => post(`up:${rig.spec.userId}`, netOf(rig), () => {
    // Un message perdu en route : le serveur ne le voit jamais.
    if (message.type === "wt:play" && dropNextPlay.delete(rig)) return;
    if (message.type === "ping") { down(rig, { type: "pong", t: message.t, serverTime: worldNow() }); return; }
    const cause = server.apply(rig.spec.userId, message as WtClientMessage, worldNow());
    if (!cause) return;
    const state = server.dto();
    for (const peer of mounted) down(peer, { type: "wt:state", state, originUserId: rig.spec.userId, cause });
  });
  for (const client of scenario.clients) rigs.push(new ClientRig(client, ITEM, uplink));

  const samples: Array<number | null> = [];
  const quiet: number[] = [];
  let lastDisturbance = 0;
  for (let t = 1; t <= scenario.durationMs; t++) {
    vi.advanceTimersByTime(1);
    queue.sort((a, b) => a.at - b.at || a.seq - b.seq);
    while (queue.length > 0 && queue[0].at <= worldNow()) queue.shift()!.run();
    for (const [index, client] of scenario.clients.entries()) {
      if (client.mountAtMs !== t) continue;
      await rigs[index].mount(server.dto(), client.startSeconds ?? START_S);
      mounted.add(rigs[index]);
    }
    for (const step of scenario.script) {
      if (step.atMs !== t) continue;
      lastDisturbance = t;
      const rig = rigs[step.who];
      if (step.gesture === "pause") rig.userPause();
      else if (step.gesture === "play") rig.userPlay();
      else if (step.gesture === "seek") rig.userSeek(step.arg!);
      else if (step.gesture === "stall") rig.stall(step.arg!);
      else if (step.gesture === "glitch") rig.player.glitch(step.arg!);
      else if (step.gesture === "selfStart") rig.selfStart();
      else if (step.gesture === "claim") rig.setClaim(step.arg!);
      else if (step.gesture === "fatal") rig.fatal();
      else if (step.gesture === "dismissAutoNext") rig.dismissAutoNext();
      else if (step.gesture === "dismissSkip") rig.dismissSkip();
      else if (step.gesture === "remoteDismiss") down(rig, { type: "wt:autonextDismiss", originUserId: rigs[1 - step.who].spec.userId });
      else if (step.gesture === "dropPlay") dropNextPlay.add(rig);
      else if (step.gesture === "mutePlaying") rig.player.muteNextPlaying = true;
      else if (step.gesture === "glitchBurst") {
        for (let k = 0; k < 28; k++) setTimeout(() => rig.player.glitch(step.arg!), k * 25);
      }
      else if (step.gesture === "stallMoving") rig.stall(step.arg!, true);
      else if (step.gesture === "roomJump") {
        // La salle saute d'un coup, sans attendre personne (un client d'avant, un geste d'administration).
        server.jump(step.arg! * 10_000_000, worldNow());
        for (const peer of mounted) down(peer, { type: "wt:state", state: server.dto(), originUserId: null, cause: "seek" });
      }
      else {
        rig.setSocket(step.arg === 1);
        // À la réouverture, la séance redemande l'état de la salle.
        if (step.arg === 1) down(rig, { type: "wt:state", state: server.dto(), originUserId: null, cause: "sync" });
      }
    }
    if (t % 250 !== 0) continue;
    const [a, b] = rigs.map((rig) => rig.player);
    const playing = !server.paused && a.moving && b.moving && a.ready && b.ready;
    if (!playing) { samples.push(null); lastDisturbance = Math.max(lastDisturbance, t); continue; }
    const gapMs = (a.truePosition() - b.truePosition()) * 1000;
    samples.push(Math.round(gapMs * 10));
    // « Établi » : cinq secondes de lecture commune après la dernière perturbation.
    if (t - lastDisturbance >= 5_000) quiet.push(Math.abs(gapMs));
  }
  for (const rig of rigs) rig.unmount();
  const result: Result = {
    devices: rigs.map((rig) => rig.device),
    traces: rigs.map((rig) => rig.trace),
    gap: {
      samples,
      maxMs: Math.round(Math.max(0, ...samples.map((s) => Math.abs(s ?? 0))) / 10),
      settledMaxMs: Math.round(Math.max(0, ...quiet) * 10) / 10,
      settledMeanMs: Math.round((quiet.reduce((sum, v) => sum + v, 0) / Math.max(1, quiet.length)) * 10) / 10,
    },
  };
  uninstallWorld();
  return result;
}

describe("moteur de synchronisation — parité de trace", () => {
  const results = new Map<Scenario, Result>();
  beforeAll(async () => {
    for (const { input } of SCENARIOS) results.set(input, await play(input));
  }, 240_000);
  parityCases("watch_together/engine_trace.cases.json", SCENARIOS, (scenario) => results.get(scenario)!);
});

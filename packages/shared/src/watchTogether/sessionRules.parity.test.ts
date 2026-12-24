/**
 * Parité des règles de séance (qui attend qui, où rejoindre, quoi geler) et
 * de « tous prêts » avec le cœur Rust
 * (`core/crates/tentacle-core/src/watch_together/{session_rules,ready_gate}.rs`)
 * — cas communs `core/parity/watch_together/{session_rules,ready_gate}.cases.json`.
 *
 * Les règles du MOTEUR de synchronisation (qui m'attend, écho de mes seeks,
 * position d'un « je charge », placement d'un « prêt ») n'ont plus de
 * TypeScript : le cœur seul les tient, éprouvé par ces cas FIGÉS. Leurs champs
 * sont relus du fichier tels quels (`retired`) ; ceux des règles qui vivent
 * encore ici sont recalculés, et doivent toujours valoir ce que rend le Rust.
 */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { WtMemberDto, WtRoomStateDto, WtSeekToken } from "../types/watchTogether";
import { isBarrierParticipant, isGroupSessionActive, wtJoinStartSeconds } from "./sessionRules";
import { wtPlayerAligned, wtRoomAllReady, wtRoomAllReadyLocally, wtSkipHeld } from "./readyGate";

const T = 1_794_000_000_000;
const member = (userId: string, over: Partial<WtMemberDto> = {}): WtMemberDto => ({
  userId, username: `nom-${userId}`, hasAvatar: false, online: true, inPlayback: true, buffering: false,
  playbackError: false, isHost: userId === "u1", joinedAt: T - 60_000, protocolVersion: 2, ...over,
});
const room = (over: Partial<WtRoomStateDto> = {}): WtRoomStateDto => ({
  groupId: "g1", hostUserId: "u1", epoch: 12, itemId: "item-a", paused: false, positionTicks: 2_760_000_000,
  stateAtServerTime: T - 4_000, pauseReason: null, waitingForUserIds: [], members: [member("u1"), member("u2")], ...over,
});

const ROOMS: Array<[string, WtRoomStateDto | null]> = [
  ["aucune salle", null],
  ["en lecture", room()],
  ["en pause par un geste", room({ paused: true, pauseReason: "user" })],
  ["gelée : u2 charge", room({ paused: true, pauseReason: "buffering", waitingForUserIds: ["u2"], barrierId: 4, waitCause: "buffering" })],
  ["gelée d'avant (sans barrière) : u1 charge", room({ paused: true, pauseReason: "buffering", waitingForUserIds: ["u1"] })],
  ["barrière de seek : tous attendus", room({ paused: true, pauseReason: "buffering", waitingForUserIds: ["u1", "u2"], barrierId: 9, waitCause: "seek", seekToken: "ab12:7" })],
  ["barrière en pause utilisateur", room({ paused: true, pauseReason: "user", waitingForUserIds: ["u1"], barrierId: 10, waitCause: "seek", seekToken: "zz99:3" })],
  ["reprise planifiée (ancre à venir)", room({ stateAtServerTime: T + 400, seekToken: "ab12:9" })],
  ["sans titre", room({ itemId: null, paused: true, pauseReason: "user", positionTicks: 0 })],
  ["u2 arrive", room({ paused: true, pauseReason: "buffering", waitingForUserIds: ["u2"], barrierId: 5, arrivingUserIds: ["u2"], allReady: false })],
  ["tous prêts dit par le serveur", room({ allReady: true })],
  ["pas tous prêts dit par le serveur", room({ allReady: false })],
  ["tous prêts dit, mais quelqu'un arrive", room({ allReady: true, arrivingUserIds: ["u2"] })],
  ["un membre hors ligne", room({ members: [member("u1"), member("u2", { online: false, inPlayback: false })] })],
  ["un membre en échec", room({ members: [member("u1"), member("u2", { playbackError: true, inPlayback: false })] })],
  ["un membre resté sur l'accueil", room({ members: [member("u1"), member("u2", { inPlayback: false })] })],
  ["un membre qui bufferise sans attente", room({ members: [member("u1"), member("u2", { buffering: true })] })],
];

interface Input {
  room: WtRoomStateDto | null; selfId: string | null; isInGroup: boolean; itemId: string | null; serverNow: number;
  rttMs: number | null; playerS: number; freezeAtS: number | null; wasReady: boolean; latestSeek: WtSeekToken | null;
}
const VARIANTS: Array<[string, Omit<Input, "room">]> = [
  ["u1 sur le titre, posé", { selfId: "u1", isInGroup: true, itemId: "item-a", serverNow: T, rttMs: 60, playerS: 276.4, freezeAtS: null, wasReady: true, latestSeek: { device: "ab12", seq: 9 } }],
  ["u2 loin, jamais prêt", { selfId: "u2", isInGroup: true, itemId: "item-a", serverNow: T, rttMs: null, playerS: 0, freezeAtS: null, wasReady: false, latestSeek: null }],
  ["u2 recharge vers 300 s", { selfId: "u2", isInGroup: true, itemId: "item-b", serverNow: T + 2_500, rttMs: 180, playerS: 289, freezeAtS: 300, wasReady: true, latestSeek: { device: "zz99", seq: 2 } }],
  ["hors groupe", { selfId: null, isInGroup: false, itemId: null, serverNow: T, rttMs: -5, playerS: 278.5, freezeAtS: null, wasReady: false, latestSeek: { device: "ab12", seq: 7 } }],
  ["identifiant vide", { selfId: "", isInGroup: true, itemId: "", serverNow: T - 9_000, rttMs: 0, playerS: 264.1, freezeAtS: 0, wasReady: true, latestSeek: null }],
];

const INPUTS: ParityInput<Input>[] = ROOMS.flatMap(([roomName, value]) =>
  VARIANTS.map(([variantName, variant]) => ({ name: `${roomName} — ${variantName}`, input: { room: value, ...variant } })));

/** Les champs FIGÉS des règles retirées, par entrée (le JSON de l'entrée, tel que le fichier le porte). */
const SESSION_RULES_CASES = join(__dirname, "..", "..", "..", "..", "core/parity/watch_together/session_rules.cases.json");
type Retired = Partial<Record<"waitedForMe" | "roomWaitingForMe" | "ownOlderSeekEcho" | "freezeS" | "readyMisplaced", unknown>>;
const RETIRED = new Map<string, Retired>(
  (JSON.parse(readFileSync(SESSION_RULES_CASES, "utf8")) as { cases: Array<{ input: unknown; expected: Retired }> }).cases
    .map((entry) => [JSON.stringify(entry.input), entry.expected]),
);

describe("règles de séance — parité", () => {
  parityCases("watch_together/session_rules.cases.json", INPUTS, (input) => {
    const retired = RETIRED.get(JSON.stringify(input)) ?? {};
    return {
      waitedForMe: retired.waitedForMe,
      barrierParticipant: isBarrierParticipant(input.room, input.selfId),
      roomWaitingForMe: retired.roomWaitingForMe,
      sessionActive: isGroupSessionActive(input.isInGroup, input.room, input.itemId ?? undefined),
      ownOlderSeekEcho: retired.ownOlderSeekEcho,
      joinStartS: input.room ? wtJoinStartSeconds(input.room, input.serverNow, input.rttMs) : null,
      freezeS: retired.freezeS,
      readyMisplaced: retired.readyMisplaced,
    };
  });
});

describe("« tous prêts » — parité", () => {
  parityCases("watch_together/ready_gate.cases.json", INPUTS, (input) => ({
    allReadyLocally: input.room ? wtRoomAllReadyLocally(input.room) : null,
    allReady: input.room ? wtRoomAllReady(input.room) : null,
    aligned: input.room ? wtPlayerAligned(input.room, input.serverNow, input.playerS) : null,
    skipHeld: wtSkipHeld(input.room, input.itemId ?? undefined),
  }));
});

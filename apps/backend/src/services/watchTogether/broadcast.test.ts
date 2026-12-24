/**
 * La projection Room → DTO, sur le seul point qui engage la compatibilité :
 * les réglages de l'hôte. Le champ est FACULTATIF — un client d'avant ne doit
 * pas le voir apparaître avec une valeur qu'il ne saurait pas lire.
 */

import { describe, expect, it, vi } from "vitest";

vi.mock("../wsManager", () => ({
  isUserOnline: () => true,
  sendToUser: () => undefined,
}));

import { roomToDto } from "./broadcast";
import type { Room } from "./roomTypes";
import { DEFAULT_PLAYBACK_SETTINGS } from "../../playback/playbackSettings";

function makeRoom(hostSettings: Room["hostSettings"]): Room {
  return {
    groupId: "g-1",
    epoch: 3,
    hostUserId: "u-hote",
    hostSettings,
    contextItemId: null,
    itemId: "item-1",
    program: null,
    programSerial: 0,
    paused: false,
    positionTicks: 0,
    stateAtServerTime: 0,
    pauseReason: null,
    waitingFor: new Set(),
    waitingSince: new Map(),
    barrierId: 0,
    barrier: null,
    waitCause: null,
    pendingSkip: null,
    skipHistory: new Map(),
    skipTimer: null,
    readyGate: null,
    arrivals: new Map(),
    seekToken: null,
    lastTickBroadcastAt: 0,
    members: new Map([
      ["u-hote", {
        userId: "u-hote", username: "Hôte", hasAvatar: false, inPlayback: true,
        buffering: false, playbackError: false, joinedAt: 1, graceTimer: null,
        protocolVersion: 1, rttMs: null, driftMs: null, playbackSocket: null, devices: new Map(),
      }],
    ]),
    lastSeekAt: new Map(),
    chat: [],
    chatSeq: 0,
    chatRate: new Map(),
    typing: new Map(),
    createdAt: 0,
  };
}

describe("roomToDto — les réglages de l'hôte", () => {
  it("les porte quand la salle les connaît", () => {
    const dto = roomToDto(makeRoom(DEFAULT_PLAYBACK_SETTINGS));
    expect(dto.hostPlaybackSettings).toEqual(DEFAULT_PLAYBACK_SETTINGS);
  });

  it("n'ajoute AUCUNE clé quand elle ne les connaît pas — compatibilité", () => {
    const dto = roomToDto(makeRoom(null));
    expect("hostPlaybackSettings" in dto).toBe(false);
  });
});

describe("roomToDto — les champs du protocole v2 sont facultatifs", () => {
  it("absents tant qu'ils ne disent rien (salle sans barrière, membre d'avant)", () => {
    const dto = roomToDto(makeRoom(null));
    expect("barrierId" in dto).toBe(false);
    expect("waitCause" in dto).toBe(false);
    expect("pendingSkip" in dto).toBe(false);
    const member = dto.members[0];
    expect("protocolVersion" in member).toBe(false);
    expect("rttMs" in member).toBe(false);
    expect("driftMs" in member).toBe(false);
    expect("avatarTag" in member).toBe(false);
  });

  it("le repère de la photo d'un membre part avec lui : l'adresse de l'image change avec la photo", () => {
    const room = makeRoom(null);
    const host = room.members.get("u-hote")!;
    room.members.set("u-hote", { ...host, hasAvatar: true, avatarTag: "tag-nouveau" });
    expect(roomToDto(room).members[0]!.avatarTag).toBe("tag-nouveau");
  });

  it("présents dès qu'ils disent quelque chose", () => {
    const room = makeRoom(null);
    room.barrierId = 3;
    room.barrier = { id: 3, targetTicks: 900, cause: "seek", openedAt: 0, resumeOnRelease: true, timer: null };
    room.waitingFor.add("u-hote");
    room.waitCause = "seek";
    room.pendingSkip = { segmentType: "Intro", segmentStartTicks: 10, toTicks: 900, skipAtPositionTicks: 60, byUserId: "u-hote", isEpisode: true };
    const m = room.members.get("u-hote")!;
    m.protocolVersion = 2; m.rttMs = 42; m.driftMs = -12;
    const dto = roomToDto(room);
    expect(dto.barrierId).toBe(3);
    expect(dto.waitCause).toBe("seek");
    // Ce que le serveur garde pour lui (le genre du titre) ne part pas.
    expect(dto.pendingSkip).toEqual({ segmentType: "Intro", segmentStartTicks: 10, toTicks: 900, skipAtPositionTicks: 60, byUserId: "u-hote" });
    expect(dto.members[0]).toMatchObject({ protocolVersion: 2, rttMs: 42, driftMs: -12 });
  });

  it("une barrière libérée n'est plus annoncée, même si le compteur a tourné", () => {
    const room = makeRoom(null);
    room.barrierId = 3;
    expect("barrierId" in roomToDto(room)).toBe(false);
  });
});

describe("roomToDto — « tous prêts » (1.31.1)", () => {
  it("dit `allReady` dès qu'un titre est lancé, faux tant que la porte n'est pas ouverte", () => {
    const room = makeRoom(null);
    expect(roomToDto(room).allReady).toBe(false);
    room.readyGate = { itemId: "item-1", expected: new Set(), openedAt: Date.now(), open: true, timer: null, deferred: null };
    expect(roomToDto(room).allReady).toBe(true);
  });

  it("pas de clé sans titre — rien à sauter", () => {
    const room = makeRoom(null);
    room.itemId = null;
    expect("allReady" in roomToDto(room)).toBe(false);
  });
});

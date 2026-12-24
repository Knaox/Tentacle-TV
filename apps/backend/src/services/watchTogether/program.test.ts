/**
 * Le titre qui attend dans une salle (`wt:program`) : dit à chacun selon ses
 * droits, jamais lancé, sans trace dans l'état que lit un client d'avant.
 */

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

type Sent = { to: string; msg: { type: string; itemId?: string | null; waits?: boolean } };
const sent: Sent[] = [];
vi.mock("../wsManager", () => ({
  isUserOnline: () => true,
  sendToUser: (to: string, msg: Sent["msg"]) => sent.push({ to, msg }),
}));

const FILM = "00000000000000000000000000000808";
const HIDDEN = "00000000000000000000000000000909";
// L'invité n'a pas droit à HIDDEN ; personne n'a droit à un titre inconnu.
vi.mock("../itemAccess/itemVisibility", () => ({
  isItemVisibleTo: async (userId: string, itemId: string) =>
    itemId === FILM || (itemId === HIDDEN && userId === "u-hote"),
}));

import { roomToDto } from "./broadcast";
import { handleProgram, sendProgram } from "./program";
import { parseWtClientMessage } from "./protocolParse";
import { addMember, createRoom, removeMember } from "./roomStore";
import type { Room } from "./roomTypes";
import { applyCommand } from "./sync";

const host = { userId: "u-hote", username: "Hôte" };
const guest = { userId: "u-invite", username: "Invité" };
const told = () => sent.filter((s) => s.msg.type === "wt:program").map((s) => [s.to, s.msg.itemId, s.msg.waits]);

let room: Room;
beforeEach(() => {
  sent.length = 0;
  room = createRoom({ ...host, hasAvatar: false }, null)!;
});
afterEach(() => {
  removeMember(guest.userId);
  removeMember(host.userId);
});

describe("le titre qui attend dans la salle", () => {
  it("se garde pour qui rejoint, et ne lance rien", async () => {
    await handleProgram(room, host, FILM);
    expect(told()).toEqual([["u-hote", FILM, true]]);
    sent.length = 0;
    addMember(room, { ...guest, hasAvatar: false });
    await sendProgram(guest.userId, room);
    expect(told()).toEqual([["u-invite", FILM, true]]);
    expect([room.itemId, room.epoch]).toEqual([null, 0]);
  });

  it("un membre sans droit sur le titre sait qu'il attend, pas lequel", async () => {
    addMember(room, { ...guest, hasAvatar: false });
    await handleProgram(room, host, HIDDEN);
    expect(told()).toEqual([["u-hote", HIDDEN, true], ["u-invite", null, true]]);
    expect(JSON.stringify(sent.filter((s) => s.to === "u-invite"))).not.toContain(HIDDEN);
    // Et il ne peut pas le proposer lui-même : le titre d'avant reste.
    await handleProgram(room, guest, HIDDEN);
    await handleProgram(room, host, "00000000000000000000000000000999");
    expect(room.program).toBe(HIDDEN);
  });

  it("l'état diffusé est celui d'avant : un client qui ne connaît pas le message ne voit rien", async () => {
    const before = roomToDto(room);
    await handleProgram(room, host, FILM);
    expect(roomToDto(room)).toEqual(before);
  });

  it("lancé, plus rien n'attend ; retiré, on le dit", async () => {
    await handleProgram(room, host, FILM);
    applyCommand(room, room.members.get(host.userId)!, { type: "wt:setItem", itemId: FILM, fromItemId: null, reason: "manual" }, () => true);
    expect(room.program).toBeNull();
    sent.length = 0;
    await sendProgram(host.userId, room);
    expect(told()).toEqual([]);
    await handleProgram(room, host, FILM);
    sent.length = 0;
    await handleProgram(room, host, null);
    expect(told()).toEqual([["u-hote", null, false]]);
  });

  it("changer d'avis sans arrêt : le débit est borné", async () => {
    for (let i = 0; i < 9; i += 1) await handleProgram(room, host, FILM);
    expect(told()).toHaveLength(6);
  });

  it("seul un vrai identifiant passe la porte", () => {
    expect(parseWtClientMessage({ type: "wt:program", itemId: FILM })).toEqual({ type: "wt:program", itemId: FILM });
    expect(parseWtClientMessage({ type: "wt:program", itemId: null })).toEqual({ type: "wt:program", itemId: null });
    for (const itemId of ["", "../users", 12, undefined, "a".repeat(400)]) {
      expect(parseWtClientMessage({ type: "wt:program", itemId })).toBeNull();
    }
  });
});

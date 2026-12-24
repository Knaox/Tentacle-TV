/**
 * Parité de la règle « vu ET à reprendre » avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/tracking/resume_over_played.rs`) —
 * cas communs `core/parity/playback/tracking.resumeOverPlayed.cases.json`.
 *
 * La règle vit dans une fonction qui lit et écrit par le réseau : un faux
 * client relève la route demandée et si une écriture a été tentée.
 */
import { describe } from "vitest";
import { clearPlayedWhenResumable } from "./resumeOverPlayed";

import { parityCases } from "@tentacle-tv/core/parity";

interface Input {
  itemId: string;
  userId: string;
  /** Ce que Jellyfin rend ; `null` : il ne répond pas. */
  data: Record<string, unknown> | null;
  writeFails: boolean;
}
interface Outcome {
  path: string;
  wrote: boolean;
  kept: number | null;
}

const T = 10_000_000;
const PLAYED: Array<boolean | undefined> = [true, false, undefined];
const TICKS: Array<number | undefined> = [undefined, 0, 1, 180 * T, 1826 * T, -5, 12.5];
const USERS = ["u1", "a1b2c3d4e5f60718293a4b5c6d7e8f90", "compte d'été", "a&b=c"];

const INPUTS: Array<{ name: string; input: Input }> = [];
for (const played of PLAYED) {
  for (const ticks of TICKS) {
    for (const writeFails of [false, true]) {
      const index = INPUTS.length;
      const data: Record<string, unknown> = {};
      if (ticks !== undefined) data.PlaybackPositionTicks = ticks;
      if (played !== undefined) data.Played = played;
      if (index % 3 === 0) data.PlayedPercentage = 42.5;
      if (index % 4 === 0) data.LastPlayedDate = "2026-10-01T16:21:26.0000000Z";
      INPUTS.push({
        name: `vu ${played}, position ${ticks}, écriture ${writeFails ? "refusée" : "prise"}`,
        input: { itemId: `item${index % 3}`, userId: USERS[index % USERS.length], data, writeFails },
      });
    }
  }
}
// La contradiction elle-même, à chaque position : vu, ET une reprise.
for (const ticks of [1, 3 * T, 180 * T, 1826 * T, 73_140_000_000, 0.5]) {
  for (const writeFails of [false, true]) {
    const index = INPUTS.length;
    INPUTS.push({
      name: `vu et repris à ${ticks} ticks, écriture ${writeFails ? "refusée" : "prise"}`,
      input: { itemId: "item1", userId: USERS[index % USERS.length], data: { PlaybackPositionTicks: ticks, PlayCount: 2, Played: true }, writeFails },
    });
  }
}
for (const userId of USERS) {
  INPUTS.push({ name: `Jellyfin ne répond pas (${userId})`, input: { itemId: "item1", userId, data: null, writeFails: false } });
  INPUTS.push({ name: `un état vide (${userId})`, input: { itemId: "item avec espace", userId, data: {}, writeFails: false } });
  INPUTS.push({ name: `vu et repris, des champs en plus (${userId})`, input: { itemId: "item1", userId, data: { Played: true, PlaybackPositionTicks: 600 * T, PlayCount: 3, IsFavorite: true, Key: "k" }, writeFails: false } });
  INPUTS.push({ name: `une position nulle (null) (${userId})`, input: { itemId: "item1", userId, data: { Played: true, PlaybackPositionTicks: null }, writeFails: false } });
}

async function play(input: Input): Promise<Outcome> {
  let path = "";
  let wrote = false;
  const kept = await clearPlayedWhenResumable({
    fetch: <R>(requested: string, init?: RequestInit): Promise<R> => {
      path = requested;
      if (init?.method === "POST") {
        wrote = true;
        return input.writeFails ? Promise.reject(new Error("réseau")) : Promise.resolve(undefined as R);
      }
      return input.data === null ? Promise.reject(new Error("réseau")) : Promise.resolve(input.data as R);
    },
  }, input.itemId, input.userId);
  return { path, wrote, kept };
}

// La règle est asynchrone, le harnais ne l'est pas : les cas sont joués d'abord.
const PLAYED_OUT = new Map<Input, Outcome>();
for (const { input } of INPUTS) PLAYED_OUT.set(input, await play(input));

describe("vu ET à reprendre — parité", () => {
  parityCases("playback/tracking.resumeOverPlayed.cases.json", INPUTS, (input) => {
    const outcome = PLAYED_OUT.get(input);
    if (!outcome) throw new Error("cas non joué");
    return outcome;
  });
});

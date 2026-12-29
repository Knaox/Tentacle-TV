import { beforeEach, describe, expect, it, vi } from "vitest";

const { asked, answer } = vi.hoisted(() => ({ asked: [] as unknown[], answer: { value: { ok: true, data: [] } as unknown } }));
vi.mock("../../../core/coreLaunch", () => ({ whenCoreLaunched: async () => undefined }));
vi.mock("@tentacle-tv/api-client", () => {
  class TentacleApiError extends Error {
    constructor(message: string, readonly status: number) { super(message); }
  }
  return {
    TentacleApiError, giveMusicRowsToEngine: vi.fn(), whenCoreDoorSettled: async () => ({}),
    askCore: async (_door: unknown, intent: unknown) => { asked.push(intent); return answer.value; },
  };
});

import { engineRows } from "./engineRows";

describe("les listes de musique viennent du moteur", () => {
  beforeEach(() => {
    asked.length = 0;
    answer.value = { ok: true, data: [] };
  });

  it("chaque liste en rangées prêtes ; une correspondance, telle quelle", async () => {
    await engineRows.music({ call: "album", id: "a" });
    await engineRows.extension({ call: "pending" });
    await engineRows.music({ call: "match", request: {} });
    expect(asked).toEqual([
      { domain: "octave", type: "musicRows", call: "album", id: "a" },
      { domain: "octave", type: "extensionRows", call: "pending" },
      { domain: "octave", type: "music", call: "match", request: {} },
    ]);
  });

  it("un refus du serveur garde son statut ; sans réponse de lui, une panne de réseau", async () => {
    answer.value = { ok: false, code: "server_not_found" };
    await expect(engineRows.music({ call: "album", id: "a" })).rejects.toMatchObject({ status: 404 });
    answer.value = { ok: false, code: "unreachable" };
    await expect(engineRows.music({ call: "home" })).rejects.toBeInstanceOf(TypeError);
  });
});

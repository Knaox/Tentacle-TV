/** Les pages gardées par le moteur, posées sous leur nom : celui des écrans d'aujourd'hui, et celui des crochets d'avant. */
import { QueryClient } from "@tanstack/react-query";
import { beforeEach, describe, expect, it, vi } from "vitest";

const engine = vi.hoisted(() => ({ kept: [] as object[], asked: [] as string[] }));
vi.mock("../../../core/coreLaunch", () => ({ whenCoreLaunched: async () => undefined }));
vi.mock("../../../me/appVersion", () => ({ APP_VERSION: "1.55.0", APP_BUILD: "7" }));
vi.mock("./formerPages", () => ({ adoptFormerPages: async () => { engine.asked.push("adopt"); } }));
vi.mock("@tentacle-tv/api-client", async () => {
  const { coreKey, corePagesKey } = await import("../../../../../../packages/api-client/src/core/data/coreKey");
  const { musicKeys } = await import("../../../../../../packages/api-client/src/music/musicQueryKeys");
  return {
    coreKey, corePagesKey, musicKeys,
    externalEntityKey: (kind: string, id: string) => ["music", "external", kind, id],
    musicPendingKey: (plugin: string) => ["music", "pending", plugin],
    whenCoreDoorSettled: async () => ({}),
    askCore: async (_door: unknown, intent: { type: string }) => { engine.asked.push(intent.type); return { ok: true, data: engine.kept }; },
  };
});

import { openKeptPages, showKeptPages } from "./keptPages";

const rows = (call: string, fields: object = {}) => ({ domain: "octave", type: "musicRows", call, ...fields });
const page = (intent: object, data: unknown) => ({ intent, data, savedAtMs: 5 });
let account = 0;

async function opened(kept: object[]): Promise<QueryClient> {
  engine.kept = kept;
  const client = new QueryClient();
  const owner = `s|${account++}`;
  expect(showKeptPages(client, owner)).toBe(false);
  await openKeptPages(owner);
  await Promise.resolve();
  expect(showKeptPages(client, owner)).toBe(true);
  return client;
}

describe("les pages gardées", () => {
  beforeEach(() => { engine.asked = []; });

  it("se posent sous la question du moteur et sous l'ancien nom, avec leur vraie date", async () => {
    const client = await opened([page(rows("playlist", { id: "p" }), { name: "Route" })]);
    expect(client.getQueryData(["core", rows("playlist", { id: "p" })])).toEqual({ name: "Route" });
    expect(client.getQueryState(["music", "playlist", "p"])?.dataUpdatedAt).toBe(5);
    // L'ancienne base d'abord, les pages ensuite.
    expect(engine.asked).toEqual(["adopt", "pages"]);
  });

  it("une liste lue page par page se remet bout à bout, dans l'ordre des curseurs", async () => {
    const albums = (cursor: string | null, next: string | null) => page(rows("albums", { sort: "name", limit: 60, cursor }), { items: [cursor], cursor: next });
    const client = await opened([albums("c2", null), albums(null, "c1"), albums("c1", "c2")]);
    const whole = client.getQueryData<{ pages: { items: unknown[] }[]; pageParams: unknown[] }>(["music", "albums", "name", 60]);
    expect(whole?.pageParams).toEqual([null, "c1", "c2"]);
    expect(whole?.pages.map((one) => one.items[0])).toEqual([null, "c1", "c2"]);
    expect(client.getQueryData(["core", rows("albums", { sort: "name", limit: 60, cursor: null }), "pages"])).toEqual(whole);
  });

  it("une page qui manque arrête la liste : la suite se redemandera", async () => {
    const client = await opened([page(rows("liked", { limit: 50, cursor: null }), { items: [], cursor: "loin" })]);
    expect(client.getQueryData<{ pages: unknown[] }>(["music", "liked", 50])?.pages).toHaveLength(1);
  });
});

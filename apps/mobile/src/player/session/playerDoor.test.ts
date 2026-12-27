import { beforeEach, expect, it, vi } from "vitest";

const api = vi.hoisted(() => ({ door: {} as object | null, session: null as object | null, order: [] as string[] }));
vi.mock("@tentacle-tv/api-client", () => ({
  whenCoreDoorSettled: async () => { api.order.push("porte"); return api.door; },
  getCoreSession: () => api.session,
  restoreCoreSession: async () => { api.order.push("session"); return null; },
}));
import { markCoreLaunched } from "../../core/coreLaunch";
import { playerDoor } from "./playerDoor";

beforeEach(() => { api.door = {}; api.session = null; api.order = []; });

// En premier : le lancement ne se dit qu'une fois.
it("un film ouvert par un lien attend que le moteur soit lancé, puis qu'il ait relu la session", async () => {
  const door = playerDoor();
  await Promise.resolve();
  expect(api.order).toEqual([]);
  markCoreLaunched();
  expect(await door).toBe(api.door);
  expect(api.order).toEqual(["porte", "session"]);
});

it("la session déjà là, rien n'est relu", async () => {
  api.session = {};
  await playerDoor();
  expect(api.order).toEqual(["porte"]);
});

it("sans moteur, il n'y a pas de session à attendre", async () => {
  api.door = null;
  expect(await playerDoor()).toBeNull();
  expect(api.order).toEqual(["porte"]);
});

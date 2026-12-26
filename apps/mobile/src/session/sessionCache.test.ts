import { beforeEach, expect, it, vi } from "vitest";

const queries = vi.hoisted(() => ({ clear: vi.fn(), invalidateQueries: vi.fn(async () => undefined) }));
const switchWtSession = vi.hoisted(() => vi.fn());
vi.mock("@tentacle-tv/api-client", () => ({ switchWtSession }));
vi.mock("../providers/queryClient", () => ({ queryClient: queries }));

const kept = new Map<string, string>();
const storage = { getItem: (key: string) => kept.get(key) ?? null };

function session(token: string, id = "u1"): void {
  kept.set("tentacle_server_url", "https://tv.example").set("tentacle_token", token).set("tentacle_user", JSON.stringify({ Id: id, Name: id }));
}

beforeEach(() => {
  vi.resetModules();
  vi.useFakeTimers();
  vi.clearAllMocks();
  kept.clear();
});

it("un jeton neuf pour le même compte : les requêtes se refont une fois les écrans au nouveau jeton", async () => {
  session("ancien");
  const app = await import("./appSession");
  await import("./sessionCache");
  app.openAppSession(storage);
  const order: string[] = [];
  app.subscribeAppSession(() => order.push("écrans"));
  queries.invalidateQueries.mockImplementation(async () => { order.push("requêtes"); return undefined; });
  session("neuf");
  app.syncAppSession();
  expect(order).toEqual(["écrans"]);
  vi.runAllTimers();
  expect(order).toEqual(["écrans", "requêtes"]);
  expect(queries.clear).not.toHaveBeenCalled();
});

it("un autre compte : rien de ce qui est en cache n'est à lui, et sa socket est la sienne", async () => {
  session("jeton");
  const app = await import("./appSession");
  await import("./sessionCache");
  app.openAppSession(storage);
  session("autre", "u2");
  app.syncAppSession();
  expect(queries.clear).toHaveBeenCalledTimes(1);
  expect(switchWtSession).toHaveBeenCalledWith("autre");
});

import { beforeEach, describe, expect, it, vi } from "vitest";

const mocks = vi.hoisted(() => ({ switchWtSession: vi.fn(), clear: vi.fn(), invalidateQueries: vi.fn(async () => {}) }));
vi.mock("@tentacle-tv/api-client", () => ({ switchWtSession: mocks.switchWtSession }));
vi.mock("../providers/queryClient", () => ({ queryClient: { clear: mocks.clear, invalidateQueries: mocks.invalidateQueries } }));

const keys = new Map<string, string>();
const storage = { getItem: (key: string) => keys.get(key) ?? null };
const as = (id: string, token: string): void => {
  keys.set("tentacle_server_url", "https://tv.example").set("tentacle_token", token).set("tentacle_user", JSON.stringify({ Id: id }));
};

beforeEach(() => {
  vi.resetModules();
  vi.clearAllMocks();
  keys.clear();
});

async function open() {
  await import("./sessionCache");
  const app = await import("./appSession");
  app.openAppSession(storage);
  return app;
}

describe("ce que l'app oublie quand la session change", () => {
  it("d'un compte à l'autre (un profil, et retour) : le cache se vide, le temps réel suit le nouveau jeton", async () => {
    as("damien", "perso");
    const { syncAppSession } = await open();
    as("zoe", "jeton-zoe");
    syncAppSession();
    as("damien", "perso");
    syncAppSession();
    expect(mocks.clear).toHaveBeenCalledTimes(2);
    expect(mocks.switchWtSession.mock.calls).toEqual([["jeton-zoe"], ["perso"]]);
  });

  it("une connexion relit ce qui attendait ; une déconnexion vide, sans rouvrir de socket", async () => {
    const { syncAppSession } = await open();
    const { setSessionExpired, isSessionExpired } = await import("../auth/sessionState");
    setSessionExpired(true);
    as("damien", "perso");
    syncAppSession();
    expect([mocks.clear.mock.calls.length, mocks.invalidateQueries.mock.calls.length, isSessionExpired()]).toEqual([0, 1, false]);
    keys.clear();
    syncAppSession();
    expect(mocks.clear).toHaveBeenCalledTimes(1);
    expect(mocks.switchWtSession).not.toHaveBeenCalled();
  });

  it("un jeton neuf pour le même compte : les requêtes se refont, l'écran reste", async () => {
    as("damien", "perso");
    const { syncAppSession } = await open();
    as("damien", "perso-2");
    syncAppSession();
    expect([mocks.clear.mock.calls.length, mocks.invalidateQueries.mock.calls.length]).toEqual([0, 1]);
  });
});

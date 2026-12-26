import { beforeEach, describe, expect, it, vi } from "vitest";

const engine = vi.hoisted(() => ({ refreshAccount: vi.fn() }));
vi.mock("../session/engineSession", () => engine);
vi.mock("../session/appSession", () => ({ getAppSession: () => ({ userId: "u1" }) }));

beforeEach(() => {
  vi.resetModules();
  vi.useFakeTimers({ now: 1_000_000 });
  engine.refreshAccount.mockReset();
});

const load = async () => ({ ...(await import("./refreshStoredUser")), ...(await import("./storedUser")) });

describe("refreshStoredUser", () => {
  it("dit si la photo a changé, et confirme un compte rendu en entier", async () => {
    const { refreshStoredUser, isStoredUserConfirmed } = await load();
    engine.refreshAccount.mockResolvedValue({ changed: true, photoChanged: true, confirmed: false });
    expect(await refreshStoredUser()).toBe(true);
    expect(isStoredUserConfirmed("u1")).toBe(false);
    engine.refreshAccount.mockResolvedValue({ changed: false, photoChanged: false, confirmed: true });
    expect(await refreshStoredUser()).toBe(false);
    expect(isStoredUserConfirmed("u1")).toBe(true);
  });

  it("hors ligne ou refusée : rien, sans rejeter", async () => {
    const { refreshStoredUser, isStoredUserConfirmed } = await load();
    engine.refreshAccount.mockResolvedValue(null);
    expect(await refreshStoredUser()).toBe(false);
    expect(isStoredUserConfirmed("u1")).toBe(false);
  });

  it("espace les relectures de confort, jamais les autres", async () => {
    const { refreshStoredUser } = await load();
    engine.refreshAccount.mockResolvedValue(null);
    await refreshStoredUser();
    await refreshStoredUser({ minIntervalMs: 60_000 });
    expect(engine.refreshAccount).toHaveBeenCalledTimes(1);
    await refreshStoredUser();
    vi.advanceTimersByTime(60_000);
    await refreshStoredUser({ minIntervalMs: 60_000 });
    expect(engine.refreshAccount).toHaveBeenCalledTimes(3);
  });
});

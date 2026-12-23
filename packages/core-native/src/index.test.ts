import { beforeEach, describe, expect, it, vi } from "vitest";
import { memoryHostStorage } from "@tentacle-tv/core";

type Listener = (event: { json: string }) => void;

/** Le module natif du binaire, ou `null` (binaire d'avant le moteur). */
let core: ReturnType<typeof fakeCore> | null = null;
let vault: Record<string, unknown> | null = null;

function fakeCore() {
  const listeners = new Set<Listener>();
  return {
    listeners,
    start: vi.fn(async (_configJson: string) => 0),
    dispatch: vi.fn(async (_intentJson: string) => '{"status":"refused","code":"no_session"}'),
    setDevice: vi.fn((_deviceJson: string) => {}),
    addListener: vi.fn((_event: string, listener: Listener) => {
      listeners.add(listener);
      return { remove: () => listeners.delete(listener) };
    }),
  };
}

vi.mock("expo", () => ({
  requireOptionalNativeModule: (name: string) => (name === "TentacleCore" ? core : name === "TentacleVault" ? vault : null),
}));

beforeEach(() => {
  vi.resetModules();
  core = null;
  vault = null;
});

describe("la porte native", () => {
  it("un binaire sans le module n'a pas de porte, et rien ne lève", async () => {
    const { nativeCoreDoor, nativeVault } = await import("./index");
    expect(nativeCoreDoor()).toBeNull();
    expect(nativeVault()).toBeNull();
  });

  it("démarre, demande et écoute par le module, une seule écoute par porte", async () => {
    core = fakeCore();
    const { nativeCoreDoor } = await import("./index");
    const door = nativeCoreDoor()!;
    expect(await door.start()).toEqual({ started: true });
    expect(await door.start()).toEqual({ started: true });
    expect(core.start).toHaveBeenCalledTimes(1);
    expect(core.addListener).toHaveBeenCalledTimes(1);
    expect(core.addListener.mock.calls[0]![0]).toBe("TentacleCoreEvent");

    expect(await door.dispatch({ domain: "session", type: "current" })).toEqual({ status: "refused", code: "no_session" });
    expect(JSON.parse(core.dispatch.mock.calls[0]![0])).toEqual({ domain: "session", type: "current" });

    const seen: unknown[] = [];
    door.subscribe((event) => seen.push(event));
    for (const listener of core.listeners) listener({ json: '{"domain":"session","type":"expired"}' });
    expect(seen).toEqual([{ domain: "session", type: "expired" }]);
  });

  it("une demande de stockage est servie par la porte, jamais montrée à l'app", async () => {
    core = fakeCore();
    const { nativeCoreDoor } = await import("./index");
    const door = nativeCoreDoor({
      storage: memoryHostStorage({ tentacle_user: "moi" }),
      device: { platform: "mobile", deviceName: "Essai", clientName: "Essai", appVersion: "0" },
    })!;
    await door.start();
    const seen: unknown[] = [];
    door.subscribe((event) => seen.push(event));
    for (const listener of core.listeners) {
      listener({ json: '{"domain":"host","type":"request","id":7,"request":{"kind":"storageGet","key":"tentacle_user"}}' });
    }
    await vi.waitFor(() => expect(core!.dispatch).toHaveBeenCalled());
    expect(JSON.parse(core.dispatch.mock.calls[0]![0])).toEqual({
      domain: "host", type: "response", id: 7, result: { kind: "value", value: "moi" },
    });
    expect(seen).toEqual([]);
  });

  it("l'identité de l'app est donnée au natif avant le démarrage", async () => {
    core = fakeCore();
    const device = { platform: "mobile", deviceName: "Essai", clientName: "Essai", appVersion: "1.40.1" } as const;
    const { nativeCoreDoor } = await import("./index");
    await nativeCoreDoor({ storage: memoryHostStorage(), device: async () => device })!.start();
    expect(core.setDevice.mock.calls.map(([json]) => JSON.parse(json))).toEqual([device]);
    expect(core.setDevice.mock.invocationCallOrder[0]!).toBeLessThan(core.start.mock.invocationCallOrder[0]!);
  });

  it("un code d'échec du moteur est un échec dit, sans écoute", async () => {
    core = fakeCore();
    core.start.mockResolvedValue(2);
    const { nativeCoreDoor } = await import("./index");
    expect(await nativeCoreDoor()!.start()).toEqual({ started: false, failure: "storage" });
    expect(core.addListener).not.toHaveBeenCalled();
  });
});

describe("le coffre natif", () => {
  it("lit, écrit et efface par le module `TentacleVault`", async () => {
    vault = { vaultGet: vi.fn(async () => "jeton"), vaultSet: vi.fn(async () => null), vaultRemove: vi.fn(async () => null) };
    const { nativeVault } = await import("./index");
    const store = nativeVault()!;
    expect(await store.getItem("tentacle_account_token:a:b")).toBe("jeton");
    await store.setItem("k", "v");
    await store.removeItem("k");
    expect(vault.vaultSet).toHaveBeenCalledWith("k", "v");
    expect(vault.vaultRemove).toHaveBeenCalledWith("k");
  });
});

import { beforeEach, describe, expect, it, vi } from "vitest";

type Listener = (event: { json: string }) => void;

/** Le module natif du binaire, ou `null` (binaire d'avant le moteur). */
let core: ReturnType<typeof fakeCore> | null = null;
let store: Record<string, unknown> | null = null;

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
  requireOptionalNativeModule: (name: string) => (name === "TentacleCore" ? core : name === "TentacleStore" ? store : null),
}));

beforeEach(() => {
  vi.resetModules();
  core = null;
  store = null;
});

const DEVICE = { platform: "mobile", deviceName: "Essai", clientName: "Essai", appVersion: "1.40.1" } as const;

describe("la porte native", () => {
  it("un binaire sans le module n'a pas de porte, et rien ne lève", async () => {
    const { nativeCoreDoor, nativeStore } = await import("./index");
    expect(nativeCoreDoor(DEVICE)).toBeNull();
    expect(nativeStore()).toBeNull();
  });

  it("démarre, demande et écoute par le module, une seule écoute par porte", async () => {
    core = fakeCore();
    const { nativeCoreDoor } = await import("./index");
    const door = nativeCoreDoor(DEVICE)!;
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

  it("l'identité de l'app est donnée au natif avant le démarrage", async () => {
    core = fakeCore();
    const { nativeCoreDoor } = await import("./index");
    await nativeCoreDoor(DEVICE)!.start();
    expect(core.setDevice.mock.calls.map(([json]) => JSON.parse(json))).toEqual([DEVICE]);
    expect(core.setDevice.mock.invocationCallOrder[0]!).toBeLessThan(core.start.mock.invocationCallOrder[0]!);
  });

  it("un code d'échec du moteur est un échec dit, sans écoute", async () => {
    core = fakeCore();
    core.start.mockResolvedValue(2);
    const { nativeCoreDoor } = await import("./index");
    expect(await nativeCoreDoor(DEVICE)!.start()).toEqual({ started: false, failure: "storage" });
    expect(core.addListener).not.toHaveBeenCalled();
  });
});

describe("le rangement natif", () => {
  it("lit l'état d'un bloc, le remplace par son numéro, et dit les écritures du moteur", async () => {
    const remove = vi.fn();
    const listeners: Array<(event: { key: string }) => void> = [];
    store = {
      snapshot: () => '{"revision":3,"filled":true,"values":{"a":"1"},"pending":{"b":null}}',
      replace: vi.fn(() => true),
      setEngineKeys: vi.fn(),
      addListener: (_event: string, listener: (event: { key: string }) => void) => {
        listeners.push(listener);
        return { remove };
      },
    };
    const { nativeStore } = await import("./index");
    const native = nativeStore()!;
    expect(native.snapshot()).toEqual({ revision: 3, filled: true, values: { a: "1" }, pending: { b: null } });
    expect(native.replace(3, { values: { a: "2" }, pending: {} })).toBe(true);
    expect(store.replace).toHaveBeenCalledWith(3, '{"values":{"a":"2"},"pending":{}}');
    native.setEngineKeys(new Set(["tentacle_user"]) as unknown as string[]);
    expect(store.setEngineKeys).toHaveBeenCalledWith(["tentacle_user"]);
    const told: string[] = [];
    const stop = native.onEngineWrite((key) => told.push(key));
    listeners[0]!({ key: "tentacle_token" });
    stop();
    expect(told).toEqual(["tentacle_token"]);
    expect(remove).toHaveBeenCalled();
  });
});

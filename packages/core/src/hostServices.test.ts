import { describe, expect, it, vi } from "vitest";
import { createCoreDoor, type CoreEvent, type CoreHabit } from "./door";
import type { DeviceInfo } from "./generated/DeviceInfo";
import type { HostRequest } from "./generated/HostRequest";
import { answerHostRequest, collateRanks, memoryHostStorage, type HostServices } from "./hostServices";

const DEVICE: DeviceInfo = { platform: "tv", deviceName: "Apple TV", clientName: "Tentacle TV - TV", appVersion: "1.11.0" };

function services(overrides: Partial<HostServices> = {}): HostServices & { storage: ReturnType<typeof memoryHostStorage> } {
  return { storage: memoryHostStorage({ tentacle_token: "jeton-d-avant" }), device: DEVICE, ...overrides } as HostServices & {
    storage: ReturnType<typeof memoryHostStorage>;
  };
}

describe("les services de la plateforme", () => {
  it("lit, écrit et efface les clés de l'app sous leurs noms", async () => {
    const host = services();
    expect(await answerHostRequest(host, { kind: "storageGet", key: "tentacle_token" })).toEqual({ kind: "value", value: "jeton-d-avant" });
    expect(await answerHostRequest(host, { kind: "storageGet", key: "tentacle_user" })).toEqual({ kind: "value", value: null });
    expect(await answerHostRequest(host, { kind: "storageSet", key: "tentacle_user", value: '{"Id":"u1"}' })).toEqual({ kind: "done" });
    expect(await answerHostRequest(host, { kind: "storageRemove", key: "tentacle_token" })).toEqual({ kind: "done" });
    expect(host.storage.entries()).toEqual({ tentacle_user: '{"Id":"u1"}' });
  });

  it("le coffre est un rangement à part ; sans lui, la plateforme le dit", async () => {
    const vault = memoryHostStorage();
    const host = services({ vault });
    await answerHostRequest(host, { kind: "vaultSet", key: "secret", value: "au coffre" });
    expect(vault.entries()).toEqual({ secret: "au coffre" });
    expect(host.storage.entries()).toEqual({ tentacle_token: "jeton-d-avant" });
    expect(await answerHostRequest(host, { kind: "vaultGet", key: "secret" })).toEqual({ kind: "value", value: "au coffre" });
    expect(await answerHostRequest(host, { kind: "vaultRemove", key: "secret" })).toEqual({ kind: "done" });
    for (const request of [{ kind: "vaultGet", key: "x" }, { kind: "vaultSet", key: "x", value: "y" }, { kind: "vaultRemove", key: "x" }] satisfies HostRequest[]) {
      expect(await answerHostRequest(services(), request)).toEqual({ kind: "failed", code: "unsupported" });
    }
  });

  it("dit qui est l'appareil, d'une valeur ou d'une fonction", async () => {
    expect(await answerHostRequest(services(), { kind: "deviceInfo" })).toEqual({ kind: "deviceInfo", device: DEVICE });
    expect(await answerHostRequest(services({ device: async () => DEVICE }), { kind: "deviceInfo" })).toEqual({ kind: "deviceInfo", device: DEVICE });
  });

  it("un échec de la plateforme est une réponse sans détail, jamais une erreur", async () => {
    const broken = services({
      storage: { getItem: () => Promise.reject(new Error("chemin /secret/token")), setItem: () => undefined, removeItem: () => undefined },
    });
    expect(await answerHostRequest(broken, { kind: "storageGet", key: "tentacle_token" })).toEqual({ kind: "failed", code: "failed" });
    expect(await answerHostRequest(undefined, { kind: "deviceInfo" })).toEqual({ kind: "failed", code: "unsupported" });
    // Une demande d'un cœur plus récent que cette app.
    expect(await answerHostRequest(services(), { kind: "futur" } as unknown as HostRequest)).toEqual({ kind: "failed", code: "unsupported" });
  });
});

describe("le tri de texte de l'hôte", () => {
  const base = { locale: null, sensitivity: "base", numeric: true } as const;
  const plain = { locale: null, sensitivity: null, numeric: false } as const;

  it("rend le rang de chaque clé, tel que localeCompare les classerait", () => {
    const keys = ["Épisode 10", "zèbre", "épisode 2", "Avatar", "Zèbre", "été"];
    const ranks = collateRanks(keys, base);
    const sorted = keys.map((_, index) => index).sort((a, b) => ranks[a]! - ranks[b]!).map((index) => keys[index]);
    expect(sorted).toEqual([...keys].sort((a, b) => a.localeCompare(b, undefined, { sensitivity: "base", numeric: true })));
    expect(sorted).toEqual(["Avatar", "épisode 2", "Épisode 10", "été", "zèbre", "Zèbre"]);
    // Égaux pour la langue : le même rang — le cœur garde leur ordre d'origine.
    expect(ranks[1]).toBe(ranks[4]);
  });

  it("sans option, la casse et les accents départagent, comme un localeCompare nu", () => {
    const keys = ["b", "á", "A", "a"];
    const ranks = collateRanks(keys, plain);
    expect(new Set(ranks).size).toBe(4);
    const sorted = keys.map((_, index) => index).sort((a, b) => ranks[a]! - ranks[b]!).map((index) => keys[index]);
    expect(sorted).toEqual([...keys].sort((a, b) => a.localeCompare(b)));
  });

  it("suit la langue demandée, et retombe sur celle de l'appareil si le moteur la refuse", () => {
    // En suédois « ä » vient après « z » ; en allemand, avec « a ».
    const keys = ["z", "ä", "a"];
    const order = (locale: string) => {
      const ranks = collateRanks(keys, { ...plain, locale });
      return keys.map((_, index) => index).sort((a, b) => ranks[a]! - ranks[b]!).map((index) => keys[index]);
    };
    expect(order("sv")).toEqual(["a", "z", "ä"]);
    expect(order("de")).toEqual(["a", "ä", "z"]);
    expect(collateRanks(["b", "a"], { ...plain, locale: "pas une langue !" })).toEqual([1, 0]);
  });

  it("répond par la porte sans rien demander à l'app, même sans services", async () => {
    const request: HostRequest = { kind: "collate", keys: ["b", "a", "B"], collation: base };
    expect(await answerHostRequest(undefined, request)).toEqual({ kind: "ranks", ranks: [1, 0, 1] });
    expect(await answerHostRequest(services(), { ...request, keys: [] })).toEqual({ kind: "ranks", ranks: [] });
  });
});

/** Un habit de doublure dont le test tient les évènements. */
function fakeHabit() {
  let emit: (eventJson: string) => void = () => {};
  const dispatched: unknown[] = [];
  const habit: CoreHabit = {
    start: async () => 0,
    dispatch: vi.fn(async (intentJson: string) => {
      dispatched.push(JSON.parse(intentJson));
      return '{"status":"ok","domain":"host","type":"response","data":{"accepted":true}}';
    }),
    subscribe: (listener) => {
      emit = listener;
    },
  };
  return { habit, dispatched, emit: (event: unknown) => emit(JSON.stringify(event)) };
}

describe("la porte et les demandes du cœur à la plateforme", () => {
  it("répond à la demande par une intention de même numéro, sans la montrer aux écouteurs", async () => {
    const { habit, dispatched, emit } = fakeHabit();
    const door = createCoreDoor(habit, services());
    await door.start();
    const seen: CoreEvent[] = [];
    door.subscribe((event) => seen.push(event));

    emit({ domain: "host", type: "request", id: 7, request: { kind: "storageGet", key: "tentacle_token" } });
    await vi.waitFor(() => expect(dispatched).toHaveLength(1));
    expect(dispatched[0]).toEqual({ domain: "host", type: "response", id: 7, result: { kind: "value", value: "jeton-d-avant" } });
    // Le jeton n'a été remis à aucun écouteur de l'app.
    expect(seen).toEqual([]);
  });

  it("sans services, répond « pas de ce service » au lieu de laisser le cœur attendre", async () => {
    const { habit, dispatched, emit } = fakeHabit();
    await createCoreDoor(habit).start();
    emit({ domain: "host", type: "request", id: 1, request: { kind: "vaultGet", key: "x" } });
    await vi.waitFor(() => expect(dispatched).toHaveLength(1));
    expect(dispatched[0]).toEqual({ domain: "host", type: "response", id: 1, result: { kind: "failed", code: "unsupported" } });
  });
});

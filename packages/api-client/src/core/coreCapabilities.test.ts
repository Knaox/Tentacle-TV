import { beforeEach, describe, expect, it, vi } from "vitest";
import { createCoreDoor, type CoreHabit } from "@tentacle-tv/core";
import { SERVER_CAPABILITY_KEYS, resolveServerCapabilities } from "@tentacle-tv/shared";
import { readServerCapabilities, serverCapabilitiesOrigin, settledServerCapabilities } from "./coreCapabilities";
import { askCore } from "./askCore";
import { getCoreDoorState, provideCoreDoor, whenCoreDoorSettled } from "./coreDoorStore";

/**
 * Les capacités du serveur lues par la porte du cœur : la première lecture ne
 * fait jamais attendre un écran, le cœur fait foi dès qu'il a répondu, et sans
 * cœur (client LG, bureau, tests) la règle TypeScript reste seule.
 */
interface FakeCore {
  habit: CoreHabit;
  intents: unknown[];
}

/** Un cœur de doublure : il répond à `capabilities` › `resolve` ce qu'on lui dit. */
function fakeCore(answer: (source: { version?: unknown; capabilities?: unknown }) => string[] | "refuse", startCode = 0): FakeCore {
  const intents: unknown[] = [];
  return {
    intents,
    habit: {
      start: async () => startCode,
      dispatch: async (intentJson) => {
        const intent = JSON.parse(intentJson) as { source: { version?: unknown; capabilities?: unknown } };
        intents.push(intent);
        const capabilities = answer(intent.source);
        if (capabilities === "refuse") return JSON.stringify({ status: "refused", code: "internal" });
        return JSON.stringify({ status: "ok", domain: "capabilities", type: "resolve", data: { capabilities, missing: [], newestMissingSince: null } });
      },
      subscribe: () => {},
    },
  };
}

const typescriptRule = (source: { version?: unknown; capabilities?: unknown }): string[] => [...resolveServerCapabilities(source)];

beforeEach(async () => {
  vi.restoreAllMocks();
  await provideCoreDoor(null);
});

describe("la porte du cœur de l'application", () => {
  it("absente tant que rien n'est remis, démarrée une fois le cœur lancé", async () => {
    expect(getCoreDoorState()).toEqual({ status: "absent", door: null, failure: null });
    const door = createCoreDoor(fakeCore(typescriptRule).habit);
    const starting = provideCoreDoor(door);
    expect(getCoreDoorState().status).toBe("starting");
    expect(await starting).toBe(door);
    expect(getCoreDoorState()).toEqual({ status: "ready", door, failure: null });
    expect(await whenCoreDoorSettled()).toBe(door);
  });

  it("un cœur qui ne démarre pas laisse l'application marcher : pas de porte, le code de l'échec", async () => {
    const warn = vi.spyOn(console, "warn").mockImplementation(() => {});
    expect(await provideCoreDoor(createCoreDoor(fakeCore(typescriptRule, 2).habit))).toBeNull();
    expect(getCoreDoorState()).toEqual({ status: "failed", door: null, failure: "storage" });
    expect(warn).toHaveBeenCalledOnce();
  });

  it("un cœur muet au démarrage est tenu pour en échec passé le délai, et une question sans réponse vaut un refus", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => {});
    const mute: CoreHabit = { start: () => new Promise(() => {}), dispatch: () => new Promise(() => {}), subscribe: () => {} };
    expect(await provideCoreDoor(createCoreDoor(mute), undefined, 5)).toBeNull();
    expect(getCoreDoorState()).toEqual({ status: "failed", door: null, failure: "unknown" });
    expect(await askCore(createCoreDoor(mute), { domain: "capabilities", type: "resolve", source: {} }, 5)).toEqual({ ok: false, code: "timeout" });
  });

  it("un habit qui lève au démarrage vaut un échec, jamais une erreur", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => {});
    const habit: CoreHabit = { start: () => Promise.reject(new Error("module absent")), dispatch: async () => "", subscribe: () => {} };
    expect(await provideCoreDoor(createCoreDoor(habit))).toBeNull();
    expect(getCoreDoorState().status).toBe("failed");
  });
});

describe("les capacités du serveur, lues par le cœur", () => {
  it("sans cœur : la règle TypeScript, seule", async () => {
    const config = { version: "1.31.0", capabilities: ["trailers.preview", "inconnue"] };
    expect([...readServerCapabilities(config)]).toEqual(["trailers.preview"]);
    await settledServerCapabilities(config);
    expect(serverCapabilitiesOrigin(config)).toBe("typescript");
  });

  it("pas de configuration : aucune capacité, le même ensemble vide à chaque lecture", () => {
    expect(readServerCapabilities(undefined).size).toBe(0);
    expect(readServerCapabilities(null)).toBe(readServerCapabilities(undefined));
    expect(serverCapabilitiesOrigin(undefined)).toBeNull();
  });

  it("le cœur confirme : l'ensemble rendu d'abord reste LE MÊME objet, et vient du cœur", async () => {
    const core = fakeCore(typescriptRule);
    await provideCoreDoor(createCoreDoor(core.habit));
    const config = { version: "1.40.0", capabilities: ["music.library", "trailers.preview"], features: { family: {} } };
    const first = readServerCapabilities(config);
    expect([...first]).toEqual(["music.library", "trailers.preview"]);
    expect(await settledServerCapabilities(config)).toBe(first);
    expect(readServerCapabilities(config)).toBe(first);
    expect(serverCapabilitiesOrigin(config)).toBe("core");
    // Seuls les deux champs que lit la règle traversent la porte, une seule fois par configuration.
    expect(core.intents).toEqual([{ domain: "capabilities", type: "resolve", source: { version: "1.40.0", capabilities: ["music.library", "trailers.preview"] } }]);
  });

  it("le cœur diffère : il fait foi, et l'écart est dit au journal", async () => {
    const warn = vi.spyOn(console, "warn").mockImplementation(() => {});
    await provideCoreDoor(createCoreDoor(fakeCore(() => ["trailers.preview", "reco.trending"]).habit));
    const config = { capabilities: ["trailers.preview", "music.library"] };
    expect([...readServerCapabilities(config)]).toEqual(["trailers.preview", "music.library"]);
    expect([...(await settledServerCapabilities(config))]).toEqual(["trailers.preview", "reco.trending"]);
    expect([...readServerCapabilities(config)]).toEqual(["trailers.preview", "reco.trending"]);
    expect(warn).toHaveBeenCalledWith("[coeur] capacités : écart avec la règle TypeScript (+reco.trending -music.library)");
  });

  it("une clé que ce client ne connaît pas ne sort jamais, même rendue par le cœur", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => {});
    await provideCoreDoor(createCoreDoor(fakeCore(() => ["trailers.preview", "pas.une.cle"]).habit));
    const config = { capabilities: ["trailers.preview"] };
    readServerCapabilities(config);
    expect([...(await settledServerCapabilities(config))]).toEqual(["trailers.preview"]);
  });

  it("le cœur refuse : l'ensemble d'attente reste", async () => {
    await provideCoreDoor(createCoreDoor(fakeCore(() => "refuse").habit));
    const config = { version: "1.30.0", capabilities: [...SERVER_CAPABILITY_KEYS] };
    const first = readServerCapabilities(config);
    expect(await settledServerCapabilities(config)).toBe(first);
    expect(first.size).toBe(SERVER_CAPABILITY_KEYS.length);
    expect(serverCapabilitiesOrigin(config)).toBe("typescript");
  });

  it("le cœur encore en démarrage : la lecture n'attend pas, sa réponse arrive ensuite", async () => {
    let release: (code: number) => void = () => {};
    const core = fakeCore(typescriptRule);
    const slow: CoreHabit = { ...core.habit, start: () => new Promise((resolve) => (release = resolve)) };
    const starting = provideCoreDoor(createCoreDoor(slow));
    const config = { capabilities: ["trailers.preview"] };
    expect([...readServerCapabilities(config)]).toEqual(["trailers.preview"]);
    expect(serverCapabilitiesOrigin(config)).toBe("typescript");
    release(0);
    await starting;
    await settledServerCapabilities(config);
    expect(serverCapabilitiesOrigin(config)).toBe("core");
  });
});

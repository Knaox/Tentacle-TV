import { beforeEach, describe, expect, it, vi } from "vitest";
import type { RNStorageAdapter } from "../storage/RNStorageAdapter";

const mocks = vi.hoisted(() => ({
  nativeCoreDoor: vi.fn(),
  provideCoreDoor: vi.fn(async (door: unknown) => door),
  setCoreLanguage: vi.fn(),
  onLanguage: vi.fn(),
  openSession: vi.fn(),
  followEngineSession: vi.fn(),
  attachCoreData: vi.fn(),
  bindEngineLooks: vi.fn(),
  bindEngineStills: vi.fn(),
  openConnectivity: vi.fn(),
  followEngineConnectivity: vi.fn(), followEngineOffline: vi.fn(),
}));

vi.mock("react-native", () => ({ Platform: { OS: "ios" } }));
vi.mock("@tentacle-tv/core-native", () => ({ nativeCoreDoor: mocks.nativeCoreDoor }));
vi.mock("@tentacle-tv/shared", () => ({ i18n: { language: "fr", on: mocks.onLanguage } }));
vi.mock("@tentacle-tv/api-client", () => ({
  provideCoreDoor: mocks.provideCoreDoor, setCoreLanguage: mocks.setCoreLanguage, attachCoreData: mocks.attachCoreData,
}));
vi.mock("../providers/queryClient", () => ({ queryClient: "cache" }));
vi.mock("./engineLooks", () => ({ bindEngineLooks: mocks.bindEngineLooks }));
vi.mock("./engineStills", () => ({ bindEngineStills: mocks.bindEngineStills }));
vi.mock("./oldReads", () => ({ followOldReads: () => undefined }));
vi.mock("../accountAccess/accountAccessStore", () => ({ followAccountAccess: () => undefined }));
vi.mock("../offline/dataSaverStore", () => ({ followEngineDataSaver: () => undefined }));
vi.mock("../offline/engineRuntime", () => ({ followEngineOffline: mocks.followEngineOffline, subscribeOfflineChanged: () => () => undefined }));
vi.mock("../offline/connectivityStore", () => ({ openConnectivity: mocks.openConnectivity, followEngineConnectivity: mocks.followEngineConnectivity }));
vi.mock("../session/engineSession", () => ({ openSession: mocks.openSession, followEngineSession: mocks.followEngineSession }));

const storage = {} as RNStorageAdapter;

beforeEach(() => {
  vi.resetModules();
  vi.clearAllMocks();
  vi.stubGlobal("__DEV__", false);
});

describe("le démarrage du moteur dans l'app", () => {
  it("un moteur qui lève au chargement laisse l'app s'ouvrir sur sa session, et son message ne se journalise pas", async () => {
    const warn = vi.spyOn(console, "warn").mockImplementation(() => {});
    mocks.nativeCoreDoor.mockImplementation(() => {
      throw new TypeError("https://adresse.privee");
    });
    const { bootCore } = await import("./coreBoot");
    expect(() => bootCore(storage)).not.toThrow();
    expect(warn).toHaveBeenCalledWith("[coeur] pas démarré (TypeError)");
    expect(mocks.openSession).toHaveBeenCalledWith(storage);
    warn.mockRestore();
  });

  it("un binaire sans moteur le dit au magasin et ne suit rien", async () => {
    mocks.nativeCoreDoor.mockReturnValue(null);
    const { bootCore } = await import("./coreBoot");
    bootCore(storage);
    expect(mocks.provideCoreDoor).toHaveBeenCalledWith(null);
    expect(mocks.openSession).toHaveBeenCalledTimes(1);
    expect(mocks.followEngineSession).not.toHaveBeenCalled();
  });

  it("démarre une fois : la session de l'app d'abord, puis celle que le moteur tient, une fois la porte remise", async () => {
    mocks.nativeCoreDoor.mockReturnValue({});
    const { bootCore } = await import("./coreBoot");
    bootCore(storage);
    bootCore(storage);
    expect(mocks.nativeCoreDoor).toHaveBeenCalledTimes(1);
    expect(mocks.nativeCoreDoor.mock.calls[0]![0]).toMatchObject({
      platform: "mobile", deviceName: "Tentacle-iOS", clientName: "Tentacle TV - Mobile",
    });
    const order = [mocks.openSession, mocks.provideCoreDoor, mocks.followEngineSession].map((mock) => mock.mock.invocationCallOrder[0]!);
    expect(order).toEqual([...order].sort((a, b) => a - b));
    expect(mocks.followEngineSession).toHaveBeenCalledWith("fr");
    // Le tableau de fraîcheur et les couleurs du moteur, une fois chacun.
    expect(mocks.attachCoreData.mock.calls).toEqual([["cache"]]);
    expect(mocks.bindEngineLooks).toHaveBeenCalledTimes(1);
    expect(mocks.bindEngineStills).toHaveBeenCalledTimes(1);
    expect(mocks.onLanguage).toHaveBeenCalledWith("languageChanged", mocks.setCoreLanguage);
  });
});

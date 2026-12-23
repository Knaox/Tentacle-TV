import { beforeEach, describe, expect, it, vi } from "vitest";
import type { RNStorageAdapter } from "../storage/RNStorageAdapter";

const mocks = vi.hoisted(() => ({
  nativeCoreDoor: vi.fn(),
  provideCoreDoor: vi.fn(async (door: unknown) => door),
  configureCoreSession: vi.fn(),
  sessionKeyWritten: vi.fn(),
  setCoreLanguage: vi.fn(),
  onLanguage: vi.fn(),
}));

vi.mock("react-native", () => ({ Platform: { OS: "ios" } }));
vi.mock("@react-native-async-storage/async-storage", () => ({ default: { getItem: async () => null } }));
vi.mock("@tentacle-tv/core-native", () => ({ nativeCoreDoor: mocks.nativeCoreDoor, nativeVault: () => null }));
vi.mock("@tentacle-tv/shared", () => ({ i18n: { language: "fr", on: mocks.onLanguage } }));
vi.mock("@tentacle-tv/api-client", () => ({
  coreHostStorage: (storage: unknown) => storage,
  provideCoreDoor: mocks.provideCoreDoor,
  configureCoreSession: mocks.configureCoreSession,
  startCoreSession: () => {
    throw new Error("le démarrage n'ouvre pas la session du moteur");
  },
  sessionKeyWritten: mocks.sessionKeyWritten,
  setCoreLanguage: mocks.setCoreLanguage,
}));

const storage = () => ({ getItem: () => null, setItem: vi.fn(), removeItem: vi.fn(), onWrite: vi.fn() }) as unknown as RNStorageAdapter;

beforeEach(() => {
  vi.resetModules();
  vi.clearAllMocks();
  vi.stubGlobal("__DEV__", false);
});

describe("le démarrage du moteur dans l'app", () => {
  it("un moteur qui lève au chargement n'empêche pas l'app de s'ouvrir, et son message ne se journalise pas", async () => {
    const warn = vi.spyOn(console, "warn").mockImplementation(() => {});
    mocks.nativeCoreDoor.mockImplementation(() => {
      throw new TypeError("https://adresse.privee");
    });
    const { bootCore } = await import("./coreBoot");
    expect(() => bootCore(storage())).not.toThrow();
    expect(warn).toHaveBeenCalledWith("[coeur] pas démarré (TypeError)");
    expect(mocks.configureCoreSession).not.toHaveBeenCalled();
    warn.mockRestore();
  });

  it("un binaire sans moteur le dit au magasin et ne suit rien", async () => {
    mocks.nativeCoreDoor.mockReturnValue(null);
    const app = storage();
    const { bootCore } = await import("./coreBoot");
    bootCore(app);
    expect(mocks.provideCoreDoor).toHaveBeenCalledWith(null);
    expect(mocks.configureCoreSession).not.toHaveBeenCalled();
    expect(app.onWrite).not.toHaveBeenCalled();
  });

  it("démarre une fois, SANS ouvrir de session, prêt à suivre celle de l'app et la langue", async () => {
    mocks.nativeCoreDoor.mockReturnValue({});
    const app = storage();
    const { bootCore } = await import("./coreBoot");
    bootCore(app);
    bootCore(app);
    expect(mocks.nativeCoreDoor).toHaveBeenCalledTimes(1);
    expect(mocks.nativeCoreDoor.mock.calls[0]![0].device).toMatchObject({
      platform: "mobile", deviceName: "Tentacle-iOS", clientName: "Tentacle TV - Mobile",
    });
    expect(mocks.configureCoreSession).toHaveBeenCalledWith({ language: "fr" });
    expect(app.onWrite).toHaveBeenCalledWith(mocks.sessionKeyWritten);
    expect(mocks.onLanguage).toHaveBeenCalledWith("languageChanged", mocks.setCoreLanguage);
  });
});

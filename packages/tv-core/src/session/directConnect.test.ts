import { describe, expect, it } from "vitest";
import { DEVICE_ACCOUNTS_KEY, DIRECT_FAMILY_CACHE_KEY, DIRECT_SESSION_KEY, directDeviceMode, directOpeningStep, parseDirectSession } from "./directConnect";
import { TV_PAIRING_TOKEN_KEY } from "./tvProfileKeys";
import { ACCOUNT_STORAGE_KEYS, PROFILE_STORAGE_KEYS } from "./unpairJournal";

const MARK = JSON.stringify({ baseUrl: "https://jellyfin.maison", serverId: "s", deviceId: "d" });
const storage = (entries: Record<string, string>) => ({ getItem: (key: string) => entries[key] ?? null });

describe("la marque d'une session directe", () => {
  it("se lit, ou ne vaut rien", () => {
    expect(parseDirectSession(MARK)).toEqual({ baseUrl: "https://jellyfin.maison", deviceId: "d" });
    expect(parseDirectSession('{"baseUrl":"https://j","deviceId":null}')).toEqual({ baseUrl: "https://j", deviceId: null });
    for (const raw of [null, "", "{", "null", "{}", '{"baseUrl":""}']) expect(parseDirectSession(raw)).toBeNull();
  });
});

describe("ce que la TV garde sans serveur Tentacle", () => {
  it("la marque part avec la session ; les comptes retenus, au déjumelage seulement", () => {
    expect(PROFILE_STORAGE_KEYS).toContain(DIRECT_SESSION_KEY);
    for (const key of [DEVICE_ACCOUNTS_KEY, DIRECT_FAMILY_CACHE_KEY]) {
      expect(PROFILE_STORAGE_KEYS).not.toContain(key);
      expect(ACCOUNT_STORAGE_KEYS).toContain(key);
    }
  });
});

describe("cette TV vit-elle sans serveur Tentacle ?", () => {
  it("un compte ouvert, des comptes à choisir, ou rien", () => {
    expect(directDeviceMode(storage({}))).toBeNull();
    expect(directDeviceMode(storage({ tentacle_token: "t", [DIRECT_SESSION_KEY]: MARK }))).toBe("session");
    expect(directDeviceMode(storage({ [DEVICE_ACCOUNTS_KEY]: "{}" }))).toBe("choosing");
  });

  it("un jumelage l'emporte, d'avant les profils comme passé aux profils", () => {
    expect(directDeviceMode(storage({ tentacle_token: "t", [DEVICE_ACCOUNTS_KEY]: "{}" }))).toBeNull();
    expect(directDeviceMode(storage({ [TV_PAIRING_TOKEN_KEY]: "p", [DEVICE_ACCOUNTS_KEY]: "{}" }))).toBeNull();
  });

  it("une marque illisible ne fait pas une session directe", () => {
    expect(directDeviceMode(storage({ tentacle_token: "t", [DIRECT_SESSION_KEY]: "{" }))).toBeNull();
  });
});

describe("l'ouverture de l'app", () => {
  it("rien ne s'ouvre sans la réponse du moteur", () => {
    expect(directOpeningStep(null, true)).toBe("failed");
    expect(directOpeningStep({ known: false, asks: false }, true)).toBe("failed");
  });

  it("la question posée l'emporte sur la session relue", () => {
    expect(directOpeningStep({ known: true, asks: true }, true)).toBe("picker");
    expect(directOpeningStep({ known: true, asks: true }, false)).toBe("picker");
  });

  it("sans question : l'accueil si un compte est ouvert, sinon la rangée", () => {
    expect(directOpeningStep({ known: true, asks: false }, true)).toBe("home");
    expect(directOpeningStep({ known: true, asks: false }, false)).toBe("picker");
  });
});

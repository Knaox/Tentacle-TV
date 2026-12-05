import { describe, expect, it, vi } from "vitest";
import { quickConnectTargetOfScan, quickConnectTargetOfTyped, type QuickConnectLookupReply } from "@tentacle-tv/shared";
import { TentacleApiError } from "../hooks/usePreferences";
import { decideStep, lookupStep, quickConnectEntryShown, type QuickConnectApproveApi } from "./quickConnectApprove";

/** La connexion rapide côté qui VALIDE (S1205) : du code lu ou tapé à « connecté » ou « refusé ». */

const reply: QuickConnectLookupReply = {
  requestId: "0123456789abcdef0123456789abcdef",
  kind: "desktop",
  deviceName: "MacBook de Damien",
  grants: "account",
  origin: "local",
  via: "server",
  keyVerified: true,
  administrator: false,
};
const refused = (status: number, error: string) => new TentacleApiError(JSON.stringify({ error }), status);

function fakeApi(over: Partial<QuickConnectApproveApi> = {}): QuickConnectApproveApi {
  return {
    lookup: vi.fn(async () => reply),
    approve: vi.fn(async () => ({ approved: true as const, deviceName: "MacBook de Damien" })),
    deny: vi.fn(async () => ({ denied: true })),
    ...over,
  };
}

const KEY = "AbCdEfGhIjKlMnOpQrStUvWxYz0123456789-_AbCdE";
const OWN = "https://tentacle.exemple.test";
const scanned = quickConnectTargetOfScan(`${OWN}/c#v=1&c=482913&k=${KEY}`)!;
const typed = quickConnectTargetOfTyped("482 913")!;

describe("lire le code", () => {
  it("le QR du bureau : le code ET la clé lue sur l'écran partent dans le corps de /lookup", async () => {
    const api = fakeApi();
    const step = await lookupStep(api, scanned, OWN);
    expect(api.lookup).toHaveBeenCalledWith({ code: "482913", key: KEY });
    expect(step).toEqual({ kind: "confirm", target: scanned, lookup: reply });
  });

  it("un code tapé : le code seul, normalisé", async () => {
    const api = fakeApi();
    await lookupStep(api, typed, OWN);
    expect(api.lookup).toHaveBeenCalledWith({ code: "482913" });
  });

  it("code inconnu, expiré, déjà validé, clé altérée : le refus du serveur", async () => {
    for (const code of ["unknown_code", "expired", "already_approved", "key_mismatch", "too_many_requests"]) {
      const step = await lookupStep(fakeApi({ lookup: async () => Promise.reject(refused(404, code)) }), typed, OWN);
      expect(step).toEqual({ kind: "refused", refusal: code });
    }
  });

  it("session de profil : le serveur refuse (`personal_session_required`), dit tel quel", async () => {
    const step = await lookupStep(fakeApi({ lookup: async () => Promise.reject(refused(403, "personal_session_required")) }), typed, OWN);
    expect(step).toEqual({ kind: "refused", refusal: "personal_session_required" });
  });

  it("un QR d'un AUTRE serveur dont le code est inconnu ici : dit comme tel", async () => {
    const other = quickConnectTargetOfScan("https://ailleurs.test/c#v=1&c=482913")!;
    const step = await lookupStep(fakeApi({ lookup: async () => Promise.reject(refused(404, "unknown_code")) }), other, OWN);
    expect(step).toEqual({ kind: "refused", refusal: "other_server" });
  });

  it("panne réseau ou réponse inattendue : `server_error`", async () => {
    expect(await lookupStep(fakeApi({ lookup: async () => Promise.reject(new TypeError("Network request failed")) }), typed, OWN)).toEqual({ kind: "refused", refusal: "server_error" });
    expect(await lookupStep(fakeApi({ lookup: async () => Promise.reject(new TentacleApiError("<html>", 502)) }), typed, OWN)).toEqual({ kind: "refused", refusal: "server_error" });
  });
});

describe("décider", () => {
  it("« Connecter » : approve avec l'identifiant de la demande, jamais le code", async () => {
    const api = fakeApi();
    expect(await decideStep(api, reply, true)).toEqual({ kind: "approved", deviceName: "MacBook de Damien" });
    expect(api.approve).toHaveBeenCalledWith(reply.requestId);
    expect(api.deny).not.toHaveBeenCalled();
  });

  it("« Ce n'est pas moi » : deny", async () => {
    const api = fakeApi();
    expect(await decideStep(api, reply, false)).toEqual({ kind: "denied" });
    expect(api.deny).toHaveBeenCalledWith(reply.requestId);
    expect(api.approve).not.toHaveBeenCalled();
  });

  it("le code a expiré entre-temps, ou les sessions de compte sont coupées : le refus", async () => {
    const gone = await decideStep(fakeApi({ approve: async () => Promise.reject(refused(404, "unknown_code")) }), reply, true);
    expect(gone).toEqual({ kind: "refused", refusal: "unknown_code" });
    const off = await decideStep(fakeApi({ approve: async () => Promise.reject(refused(403, "account_sessions_unavailable")) }), reply, true);
    expect(off).toEqual({ kind: "refused", refusal: "account_sessions_unavailable" });
  });
});

describe("l'entrée", () => {
  it("capacité déclarée, connexion rapide allumée, session personnelle : montrée", () => {
    expect(quickConnectEntryShown({ capable: true, features: { enabled: true, account: true, relay: true }, profileSession: false })).toBe(true);
    expect(quickConnectEntryShown({ capable: true, features: undefined, profileSession: false })).toBe(true);
  });

  it("capacité absente (serveur d'avant), coupée par l'administration, ou session de profil : absente", () => {
    expect(quickConnectEntryShown({ capable: false, features: undefined, profileSession: false })).toBe(false);
    expect(quickConnectEntryShown({ capable: true, features: { enabled: false, account: false, relay: false }, profileSession: false })).toBe(false);
    expect(quickConnectEntryShown({ capable: true, features: { enabled: true, account: true, relay: true }, profileSession: true })).toBe(false);
  });
});

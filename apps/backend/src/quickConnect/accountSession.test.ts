import { afterEach, describe, expect, it, vi } from "vitest";

const state = vi.hoisted(() => ({ noted: [] as string[], settled: [] as string[], cleaned: [] as string[], quickConnect: [] as boolean[] }));

vi.mock("../services/configStore", () => ({ getJellyfinUrl: () => "http://jellyfin.test" }));
vi.mock("../services/jellyfinIdentity", () => ({
  deviceIdForOpaque: async (_kind: string, ...parts: string[]) => `appareil:${parts.join("|")}`,
  buildAuthHeader: (parts: { device: string; deviceId: string }) => `MediaBrowser Device="${parts.device}", DeviceId="${parts.deviceId}"`,
}));
vi.mock("../services/jellyfinDeviceCleanup", () => ({
  noteJellyfinDevice: async (id: string) => void state.noted.push(id),
  settleJellyfinDevice: async (id: string) => void state.settled.push(id),
  cleanupJellyfinDevice: async (id: string) => (state.cleaned.push(id), true),
}));
vi.mock("./quickConnectSettings", () => ({ noteJellyfinQuickConnect: (enabled: boolean) => void state.quickConnect.push(enabled) }));

import { prepareAccountSession } from "./accountSession";

type Reply = { status: number; body?: unknown };
const calls: Array<{ url: string; authorization: string; body: string | null }> = [];

function jellyfin(replies: Record<string, Reply>) {
  vi.stubGlobal("fetch", async (url: string, init: RequestInit) => {
    const path = new URL(url).pathname;
    calls.push({ url, authorization: (init.headers as Record<string, string>).Authorization, body: (init.body as string) ?? null });
    const reply = replies[path] ?? { status: 404 };
    return new Response(reply.body === undefined ? null : JSON.stringify(reply.body), { status: reply.status });
  });
}

const input = { approverToken: "jeton-de-celui-qui-valide", username: "Léa", deviceName: "iPhone", deviceId: "tel-1" };

afterEach(() => {
  vi.unstubAllGlobals();
  calls.length = 0;
  Object.assign(state, { noted: [], settled: [], cleaned: [], quickConnect: [] });
});

describe("la session de compte d'une connexion rapide", () => {
  it("approuve avec le jeton de CELUI QUI VALIDE, ne retire le jeton qu'au retrait, puis solde le journal", async () => {
    jellyfin({
      "/QuickConnect/Initiate": { status: 200, body: { Secret: "secret-jellyfin", Code: "123456" } },
      "/QuickConnect/Authorize": { status: 200, body: true },
      "/Users/AuthenticateWithQuickConnect": { status: 200, body: { AccessToken: "jeton-neuf", User: { Id: "u1" }, ServerId: "jf" } },
    });
    const outcome = await prepareAccountSession(input);
    if (!outcome.ok) throw new Error("préparation attendue");
    // Le même identifiant d'appareil que la connexion par mot de passe dériverait.
    expect(outcome.prepared.jellyfinDeviceId).toBe("appareil:tel-1|Léa");
    expect(calls.map((call) => new URL(call.url).pathname)).toEqual(["/QuickConnect/Initiate", "/QuickConnect/Authorize"]);
    expect(calls[0].authorization).toContain('Device="iPhone"');
    expect(calls[1].authorization).toBe('MediaBrowser Token="jeton-de-celui-qui-valide"');
    expect(state.noted).toEqual(["appareil:tel-1|Léa"]);
    expect(state.settled).toEqual([]);

    expect(await outcome.prepared.redeem()).toEqual({ session: "account", AccessToken: "jeton-neuf", User: { Id: "u1" }, ServerId: "jf", DeviceId: "appareil:tel-1|Léa" });
    expect(calls[2].body).toBe('{"Secret":"secret-jellyfin"}');
    expect(state.settled).toEqual(["appareil:tel-1|Léa"]);
    expect(state.cleaned).toEqual([]);
  });

  it("Quick Connect coupé sur Jellyfin : dit, noté, rien au journal", async () => {
    jellyfin({ "/QuickConnect/Initiate": { status: 401 } });
    expect(await prepareAccountSession(input)).toEqual({ ok: false, reason: "disabled" });
    expect(state.quickConnect).toEqual([false]);
    expect(state.noted).toEqual([]);
  });

  it("Jellyfin refuse le compte à l'approbation : l'appareil frappé est défait", async () => {
    jellyfin({ "/QuickConnect/Initiate": { status: 200, body: { Secret: "s", Code: "123456" } }, "/QuickConnect/Authorize": { status: 403 } });
    expect(await prepareAccountSession(input)).toEqual({ ok: false, reason: "refused" });
    expect(state.cleaned).toEqual(["appareil:tel-1|Léa"]);
  });

  it("jamais retirée, ou jeton disparu : l'appareil frappé est supprimé de Jellyfin", async () => {
    jellyfin({
      "/QuickConnect/Initiate": { status: 200, body: { Secret: "s", Code: "123456" } },
      "/QuickConnect/Authorize": { status: 200, body: true },
      "/Users/AuthenticateWithQuickConnect": { status: 404 },
    });
    const outcome = await prepareAccountSession(input);
    if (!outcome.ok) throw new Error("préparation attendue");
    expect(await outcome.prepared.redeem()).toBeNull();
    await outcome.prepared.discard();
    expect(state.cleaned).toEqual(["appareil:tel-1|Léa", "appareil:tel-1|Léa"]);
    expect(state.settled).toEqual([]);
  });

  it("Jellyfin muet : injoignable, sans rien préparer", async () => {
    vi.stubGlobal("fetch", async () => {
      throw new Error("réseau");
    });
    expect(await prepareAccountSession(input)).toEqual({ ok: false, reason: "unreachable" });
  });
});

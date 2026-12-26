import { afterEach, describe, expect, it, vi } from "vitest";
import type { JellyfinRouteView } from "@tentacle-tv/core/generated/JellyfinRouteView";
import { isRelayBase, jellyfinRouteFor, noteJellyfinRoute, provideJellyfinRouteReporter } from "../core/jellyfinRoute";
import { directMediaUrl } from "./directRoute";
import { routedFetch } from "./routedFetch";

/**
 * Le TypeScript qui parle encore à Jellyfin APPLIQUE la route du cœur : il ne
 * la décide pas. Ici le cœur est remplacé par ce qu'il dirait (`noteJellyfinRoute`).
 */
const RELAY = "https://tentacle.test/api/jellyfin";
const LOCAL = "http://192.168.1.20:8096";

const view = (route: Partial<JellyfinRouteView>): JellyfinRouteView => ({
  kind: "relay", reason: "probing", baseUrl: RELAY, relayUrl: RELAY, ...route,
});
const besideServer = view({ kind: "direct", reason: "reachable", baseUrl: LOCAL });

const state = () => ({ consecutive401Count: 0, authRefreshInProgress: false });
const call = (method = "GET") =>
  routedFetch<{ Items: unknown[] }>(RELAY, { path: "/Items", init: { method }, accessToken: "jeton", useCredentials: false, authHeader: 'MediaBrowser Client="x", Token="jeton"' }, state());

afterEach(() => {
  vi.unstubAllGlobals();
  noteJellyfinRoute(null);
  provideJellyfinRouteReporter(null);
});

describe("la route d'un client, d'après le cœur", () => {
  it("le relais de la session du cœur passe en direct quand le cœur l'a dit", () => {
    noteJellyfinRoute(besideServer);
    expect(jellyfinRouteFor(`${RELAY}/`)).toEqual({ baseUrl: LOCAL, proxy: false, relayUrl: RELAY });
    noteJellyfinRoute(view({ reason: "restrictedAccount" }));
    expect(jellyfinRouteFor(RELAY)).toEqual({ baseUrl: RELAY, proxy: true, relayUrl: null });
  });

  it("une adresse qui n'est pas celle de la session du cœur garde la sienne : jamais le jeton chez un autre Jellyfin", () => {
    noteJellyfinRoute(besideServer);
    expect(jellyfinRouteFor("https://autre.test/api/jellyfin")).toEqual({ baseUrl: "https://autre.test/api/jellyfin", proxy: true, relayUrl: null });
    noteJellyfinRoute(null);
    expect(jellyfinRouteFor("https://jellyfin.test")).toEqual({ baseUrl: "https://jellyfin.test", proxy: false, relayUrl: null });
  });

  it("une adresse déjà fabriquée garde la forme de sa base : relais (api_key) ou Jellyfin (ApiKey)", () => {
    noteJellyfinRoute(besideServer);
    expect(isRelayBase(RELAY)).toBe(true);
    expect(isRelayBase(LOCAL)).toBe(false);
    expect(directMediaUrl(RELAY, `${RELAY}/Videos/1/stream?api_key=jeton`, "jeton")).toBe(`${RELAY}/Videos/1/stream?api_key=jeton`);
    expect(directMediaUrl(LOCAL, `${LOCAL}/Videos/1/stream?api_key=jeton`, "jeton")).toContain("ApiKey=jeton");
  });
});

describe("routedFetch", () => {
  it("en direct à côté du serveur : Jellyfin lui-même, avec l'autorisation MediaBrowser", async () => {
    noteJellyfinRoute(besideServer);
    const fetchMock = vi.fn(async () => new Response(JSON.stringify({ Items: [] }), { status: 200 }));
    vi.stubGlobal("fetch", fetchMock);
    await call();
    const [url, init] = fetchMock.mock.calls[0] as unknown as [string, RequestInit];
    expect(url).toBe(`${LOCAL}/Items`);
    expect((init.headers as Record<string, string>).Authorization).toContain("MediaBrowser");
  });

  it("Jellyfin muet : le relais aussitôt, la requête y est rejouée, le cœur l'apprend", async () => {
    noteJellyfinRoute(besideServer);
    const failed = vi.fn();
    provideJellyfinRouteReporter({ failed, networkChanged: vi.fn() });
    const fetchMock = vi.fn(async (url: string) => {
      if (url.startsWith(LOCAL)) throw new TypeError("Network request failed");
      return new Response(JSON.stringify({ Items: [1] }), { status: 200 });
    });
    vi.stubGlobal("fetch", fetchMock);
    await expect(call()).resolves.toEqual({ Items: [1] });
    expect(fetchMock.mock.calls.map(([url]) => url)).toEqual([`${LOCAL}/Items`, `${RELAY}/Items`]);
    expect(failed).toHaveBeenCalledTimes(1);
  });

  it("une réponse de Jellyfin, même un refus, n'est pas une panne de route", async () => {
    noteJellyfinRoute(besideServer);
    const failed = vi.fn();
    provideJellyfinRouteReporter({ failed, networkChanged: vi.fn() });
    vi.stubGlobal("fetch", vi.fn(async () => new Response("", { status: 404 })));
    await expect(call()).rejects.toMatchObject({ status: 404 });
    expect(failed).not.toHaveBeenCalled();
  });

  it("par le relais quand le cœur le dit : X-Emby-*, une seule adresse", async () => {
    noteJellyfinRoute(view({ reason: "web" }));
    const fetchMock = vi.fn(async () => new Response(JSON.stringify({ Items: [] }), { status: 200 }));
    vi.stubGlobal("fetch", fetchMock);
    await call("POST");
    const [url, init] = fetchMock.mock.calls[0] as unknown as [string, RequestInit];
    expect(url).toBe(`${RELAY}/Items`);
    expect((init.headers as Record<string, string>)["X-Emby-Token"]).toBe("jeton");
  });
});

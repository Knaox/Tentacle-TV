import { afterEach, describe, expect, it, vi } from "vitest";
import { fetchWithRetry } from "./fetchWithRetry";
import { directMediaUrl, isLibraryViewsPath, isTentacleProxy, keepSupportedLibraries, trickplayTileUrlFor } from "./directRoute";

/**
 * Le client Jellyfin face à Jellyfin LUI-MÊME (session directe) : ce que le
 * mandataire Tentacle faisait en passant, et que le client fait alors seul.
 * Face au mandataire, rien ne change.
 */
const JELLYFIN = "http://jellyfin.test:8096";
const PROXY = "https://serveur.test/api/jellyfin";

afterEach(() => vi.unstubAllGlobals());

function stubFetch(body: unknown): ReturnType<typeof vi.fn> {
  const spy = vi.fn(async () => new Response(JSON.stringify(body), { status: 200 }));
  vi.stubGlobal("fetch", spy);
  return spy;
}

const headersOf = (spy: ReturnType<typeof vi.fn>): Record<string, string> => (spy.mock.calls[0][1] as { headers: Record<string, string> }).headers;
const state = () => ({ consecutive401Count: 0, authRefreshInProgress: false });
const VIEWS = { Items: [{ Id: "f", CollectionType: "movies", Type: "CollectionFolder" }, { Id: "m", CollectionType: "music", Type: "CollectionFolder" }], TotalRecordCount: 2 };

describe("la route : mandataire Tentacle ou Jellyfin lui-même", () => {
  it("reconnaît le mandataire à la fin de sa base", () => {
    expect(isTentacleProxy(PROXY)).toBe(true);
    expect(isTentacleProxy("/api/jellyfin")).toBe(true);
    expect(isTentacleProxy(JELLYFIN)).toBe(false);
  });

  it("en direct : Authorization MediaBrowser, jamais X-Emby-* (Jellyfin 12 les refuse)", async () => {
    const spy = stubFetch({});
    await fetchWithRetry({ baseUrl: JELLYFIN, path: "/Users/Me", accessToken: "jeton", useCredentials: false, authHeader: 'MediaBrowser Client="x", Token="jeton"', tentacleProxy: false }, state());
    expect(headersOf(spy).Authorization).toBe('MediaBrowser Client="x", Token="jeton"');
    expect(headersOf(spy)["X-Emby-Token"]).toBeUndefined();
    expect(headersOf(spy)["X-Emby-Authorization"]).toBeUndefined();
  });

  it("vers le mandataire : X-Emby-*, comme avant", async () => {
    const spy = stubFetch({});
    await fetchWithRetry({ baseUrl: PROXY, path: "/Users/Me", accessToken: "jeton", useCredentials: false, authHeader: "MediaBrowser …", tentacleProxy: true }, state());
    expect(headersOf(spy)["X-Emby-Token"]).toBe("jeton");
    expect(headersOf(spy)["X-Emby-Authorization"]).toBe("MediaBrowser …");
    expect(headersOf(spy).Authorization).toBeUndefined();
  });
});

describe("les bibliothèques : films, séries, mélangées — le tri du mandataire", () => {
  it("reconnaît la route des vues, ancienne et nouvelle forme", () => {
    expect(isLibraryViewsPath("/Users/u1/Views")).toBe(true);
    expect(isLibraryViewsPath("/UserViews?userId=u1")).toBe(true);
    expect(isLibraryViewsPath("/Users/u1/Items?ParentId=x")).toBe(false);
  });

  it("garde films, séries et dossiers sans type ; écarte musique, livres, chaînes d'extension", () => {
    const body = { Items: [
      { Id: "f", CollectionType: "movies" }, { Id: "s", CollectionType: "tvshows" }, { Id: "x", Type: "CollectionFolder" },
      { Id: "m", CollectionType: "music" }, { Id: "c", Type: "Channel" },
    ], TotalRecordCount: 5 };
    expect(keepSupportedLibraries(body)).toEqual({ Items: body.Items.slice(0, 3), TotalRecordCount: 3 });
    expect(keepSupportedLibraries("illisible")).toBe("illisible");
  });

  it("en direct le client trie ; par le mandataire il ne touche à rien", async () => {
    stubFetch(VIEWS);
    const direct = await fetchWithRetry<typeof VIEWS>({ baseUrl: JELLYFIN, path: "/Users/u1/Views", accessToken: "j", useCredentials: false, authHeader: "a", tentacleProxy: false }, state());
    expect(direct.Items.map((view) => view.Id)).toEqual(["f"]);
    stubFetch(VIEWS);
    const proxied = await fetchWithRetry<typeof VIEWS>({ baseUrl: PROXY, path: "/Users/u1/Views", accessToken: "j", useCredentials: false, authHeader: "a", tentacleProxy: true }, state());
    expect(proxied.Items).toHaveLength(2);
  });
});

describe("les adresses de média", () => {
  it("le jeton passe sous ApiKey vers Jellyfin, reste api_key vers le mandataire", () => {
    expect(directMediaUrl(JELLYFIN, `${JELLYFIN}/Videos/i/stream?api_key=j&Static=true`, "j")).toBe(`${JELLYFIN}/Videos/i/stream?Static=true&ApiKey=j`);
    expect(directMediaUrl(PROXY, `${PROXY}/Videos/i/stream?api_key=j`, "j")).toBe(`${PROXY}/Videos/i/stream?api_key=j`);
    // Une adresse sans jeton (cookie du web) ne reçoit rien.
    expect(directMediaUrl(JELLYFIN, `${JELLYFIN}/Videos/i/stream?Static=true`, "j")).toBe(`${JELLYFIN}/Videos/i/stream?Static=true`);
  });

  it("la planche trickplay : la route de Jellyfin en direct, celle du mandataire sinon", () => {
    expect(trickplayTileUrlFor(JELLYFIN, "j", "i1", "ms1", 320, 4)).toBe(`${JELLYFIN}/Videos/i1/Trickplay/320/4.jpg?MediaSourceId=ms1&ApiKey=j`);
    expect(trickplayTileUrlFor(PROXY, "j", "i1", "ms1", 320, 4)).toBe(`${PROXY}/items/i1/trickplay/320/4.jpg?mediaSourceId=ms1&api_key=j`);
  });
});

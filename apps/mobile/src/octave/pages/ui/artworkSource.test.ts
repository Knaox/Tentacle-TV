import { describe, expect, it, vi } from "vitest";

vi.mock("@tentacle-tv/api-client", () => ({ releaseArtForPixels: (url: string) => url }));

import { artworkOfUrl, artworkSource, signedUri, sizedUri } from "./artworkSource";

const access = { base: "https://srv", signature: "api_key=SECRET" };
const own = (uri: string) => ({ uri, ours: true });

describe("la source d'une pochette", () => {
  it("la clé du cache disque ne porte jamais la signature ; l'adresse, si", () => {
    expect(artworkSource(own("https://srv/a?tag=1"), null, 100, access, false)).toEqual({ uri: "https://srv/a?tag=1&api_key=SECRET", cacheKey: "https://srv/a?tag=1" });
    expect(artworkSource(own("https://srv/a"), null, 100, access, false)).toEqual({ uri: "https://srv/a?api_key=SECRET", cacheKey: "https://srv/a" });
  });

  it("deux sessions, une même pochette : une même clé", () => {
    const later = { base: "https://srv", signature: "api_key=AUTRE" };
    expect(artworkSource(own("https://srv/a"), null, 1, access, false)?.cacheKey).toBe(artworkSource(own("https://srv/a"), null, 1, later, false)?.cacheKey);
  });

  it("l'image d'un autre hôte part telle quelle", () => {
    expect(signedUri("https://lh3.example/img=w544", undefined, access)).toBe("https://lh3.example/img=w544");
    expect(artworkOfUrl("https://lh3.example/img", access)).toEqual({ uri: "https://lh3.example/img" });
  });

  it("hors ligne, la pochette gardée sur l'appareil passe avant le serveur", () => {
    const art = own("https://srv/a");
    expect(artworkSource(art, "file:///c.jpg", 1, access, true)).toEqual({ uri: "file:///c.jpg" });
    expect(artworkSource(art, "file:///c.jpg", 1, access, false)?.cacheKey).toBe("https://srv/a");
    expect(artworkSource(null, "file:///c.jpg", 1, access, false)).toEqual({ uri: "file:///c.jpg" });
  });

  it("rien : rien ; un fichier de l'appareil garde son adresse", () => {
    expect(artworkSource(null, null, 1, access, true)).toBeNull();
    expect(artworkSource(artworkOfUrl("file:///x.jpg", access), null, 1, access, false)).toEqual({ uri: "file:///x.jpg" });
  });

  it("une pochette importée : la plus petite taille qui couvre sa place, sinon l'entière", () => {
    const art = { uri: "full", steps: [{ px: 300, uri: "300" }, { px: 700, uri: "700" }] };
    expect(sizedUri(art, 138)).toBe("300");
    expect(sizedUri(art, 301)).toBe("700");
    expect(sizedUri(art, 1_290)).toBe("full");
  });

  it("une adresse que le moteur n'a pas rendue prête prend la racine qu'il dit ; sans elle, rien", () => {
    expect(artworkOfUrl("/api/music/artwork/1", access)).toEqual(own("https://srv/api/music/artwork/1"));
    expect(artworkOfUrl("/api/music/artwork/1", null)).toBeNull();
    expect(artworkOfUrl("https://srv/api/x", access)).toEqual(own("https://srv/api/x"));
  });
});

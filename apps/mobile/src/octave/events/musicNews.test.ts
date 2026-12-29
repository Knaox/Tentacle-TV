import { describe, expect, it } from "vitest";
import { rereadsOf, type MusicNews } from "./musicNews";

const news = (about: MusicNews["about"], names: string[] | null = null, here = false): MusicNews => ({ about, names, here });
const keys = (one: MusicNews) => rereadsOf(one).keys.map((key) => key.slice(1).join(":"));

describe("ce que relisent les pages encore en TypeScript", () => {
  it("une playlist changée ailleurs : elle, la liste, l'accueil et les rubriques, pas les autres playlists", () => {
    expect(keys(news(["musicPlaylists"], ["p1"]))).toEqual(["playlist:p1", "playlists", "home", "shelves"]);
    expect(rereadsOf(news(["musicPlaylists"], ["p1"])).pages).toEqual([{ kind: "playlist", id: "p1" }]);
  });

  it("une attente résolue : les likés, les playlists, l'attente, et ce qui vient d'ailleurs se reconnaît", () => {
    const shown = keys(news(["musicPending", "musicLikes", "musicPlaylists"]));
    for (const key of ["pending", "liked", "playlist", "playlists", "home", "external", "external-search"]) expect(shown).toContain(key);
    expect(new Set(shown).size).toBe(shown.length);
  });

  it("le tri d'une liste : elle seule, rangée ou montrée", () => {
    expect(keys(news(["musicOrders"], ["liked"]))).toEqual(["list-prefs:liked"]);
    expect(rereadsOf(news(["musicOrders"], ["liked"])).pages).toEqual([{ kind: "prefs", key: "liked" }]);
  });

  it("l'extension coupée ou rallumée : la liste des extensions, et toute la musique", () => {
    const all = rereadsOf(news(["extensions", "musicLibrary", "musicPlaylists", "musicLikes", "musicShelves", "musicOrders", "musicPending", "musicEnrich"])).keys;
    expect(all).toContainEqual(["plugins", "active"]);
    expect(all).toContainEqual(["music", "list-prefs"]);
    expect(all).toContainEqual(["music", "enrich"]);
  });

  it("un geste d'ici est déjà à l'image, et ce qui n'est pas de la musique ne regarde pas Octave", () => {
    expect(rereadsOf(news(["musicPlaylists"], null, true)).keys).toEqual([]);
    expect(rereadsOf(news(["resume", "nextUp"])).keys).toEqual([]);
  });
});

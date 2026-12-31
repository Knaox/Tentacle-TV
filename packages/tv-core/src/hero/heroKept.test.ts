import { describe, expect, it } from "vitest";
import { HERO_KEPT_PROFILES, heroKeeps, readKeptHero, writeKeptHero } from "./heroKept";

const film = (id: string) => ({ Id: id, Name: id, Type: "Movie", Overview: "x".repeat(900), UserData: { PlayedPercentage: 12 }, MediaSources: [{ Id: "m" }] });
const reco = { choice: "reco", items: ["a", "b"].map(film), recos: [{ key: "movie:1" }] };

describe("les derniers titres du bandeau, gardés sur l'appareil", () => {
  it("reviennent pour le même profil et le même choix, jamais pour un autre", () => {
    const raw = writeKeptHero(null, "damien", reco);
    expect(readKeptHero<{ Id: string }, { key: string }>(raw, "damien", "reco")).toMatchObject({ items: [{ Id: "a" }, { Id: "b" }], recos: [{ key: "movie:1" }] });
    expect(readKeptHero(raw, "damien", "recoMovies")).toBeNull();
    expect(readKeptHero(raw, "invite", "reco")).toBeNull();
    expect(readKeptHero(raw, null, "reco")).toBeNull();
  });

  it("un titre fixe se garde sous son nom : un autre titre n'en hérite pas", () => {
    const raw = writeKeptHero(null, "damien", { choice: "fixed:x", items: [film("x")], recos: [] });
    expect(readKeptHero(raw, "damien", "fixed:x")).not.toBeNull();
    expect(readKeptHero(raw, "damien", "fixed:y")).toBeNull();
  });

  it("une reprise ne se garde pas", () => {
    expect([heroKeeps("resume"), heroKeeps(null), heroKeeps("reco"), heroKeeps("random")]).toEqual([false, false, true, true]);
  });

  it("reste court : l'essentiel d'un titre, et quelques profils", () => {
    let raw: string | null = null;
    for (let i = 0; i < 12; i++) raw = writeKeptHero(raw, `p${i}`, { ...reco, items: Array.from({ length: 9 }, (_, n) => film(`${n}`)) });
    const shelf = JSON.parse(raw as string) as Record<string, { items: Record<string, unknown>[] }>;
    expect(Object.keys(shelf)).toHaveLength(HERO_KEPT_PROFILES);
    expect(shelf.p11.items).toHaveLength(5);
    expect(Object.keys(shelf.p11.items[0]).sort()).toEqual(["Id", "Name", "Overview", "Type"]);
    expect((raw as string).length).toBeLessThan(20_000);
  });

  it("une valeur illisible vaut rien, et se récrit", () => {
    for (const bad of ["{", "[]", "3", '{"damien":{"choice":"reco","items":[null]}}']) {
      expect(readKeptHero(bad, "damien", "reco")).toBeNull();
      expect(readKeptHero(writeKeptHero(bad, "damien", reco), "damien", "reco")).not.toBeNull();
    }
  });
});

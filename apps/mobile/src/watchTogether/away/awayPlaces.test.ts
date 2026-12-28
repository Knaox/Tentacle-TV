import { describe, expect, it } from "vitest";
import { awayPlace } from "./awayPlaces";

describe("où la soirée se rappelle à soi", () => {
  it("l'accueil, une fiche, les réglages, l'affinité : les messages et la pastille", () => {
    for (const path of ["/", "/media/42", "/settings", "/watch-together/affinity"]) expect(awayPlace(path, true)).toEqual({ notes: true, door: true });
  });
  it("la salle a son bouton : les messages seulement", () => {
    expect(awayPlace("/watch-together", true)).toEqual({ notes: true, door: false });
  });
  it("rien au lecteur, dans la musique, avant d'être chez soi, ni sans groupe", () => {
    const nothing = { notes: false, door: false };
    expect(awayPlace("/watch/42", true)).toEqual(nothing);
    expect(awayPlace("/listening", true)).toEqual(nothing);
    expect(awayPlace("/who-is-watching", true)).toEqual(nothing);
    expect(awayPlace("/octave", true)).toEqual(nothing);
    expect(awayPlace("/octave/album/42", true)).toEqual(nothing);
    expect(awayPlace("/", false)).toEqual(nothing);
  });
});

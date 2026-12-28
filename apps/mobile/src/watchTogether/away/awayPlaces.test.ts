import { describe, expect, it } from "vitest";
import { awayPlace } from "./awayPlaces";

const evening = { inRoom: true, music: false };

describe("où la soirée se rappelle à soi", () => {
  it("l'accueil, une fiche, les réglages, l'affinité : les messages et la pastille", () => {
    for (const path of ["/", "/media/42", "/settings", "/watch-together/affinity"]) expect(awayPlace(path, evening)).toEqual({ notes: true, door: true });
  });
  it("la salle a son bouton : les messages seulement", () => {
    expect(awayPlace("/watch-together", evening)).toEqual({ notes: true, door: false });
  });
  it("rien au lecteur, dans la musique, avant d'être chez soi, ni sans groupe", () => {
    const nothing = { notes: false, door: false };
    expect(awayPlace("/watch/42", evening)).toEqual(nothing);
    expect(awayPlace("/listening", evening)).toEqual(nothing);
    expect(awayPlace("/who-is-watching", evening)).toEqual(nothing);
    expect(awayPlace("/", { inRoom: true, music: true })).toEqual(nothing);
    expect(awayPlace("/octave/album/42", evening)).toEqual(nothing);
    expect(awayPlace("/", { inRoom: false, music: false })).toEqual(nothing);
  });
});

import { describe, expect, it } from "vitest";
import { entryPosition, parseExplicitPlace, parseNewTracks } from "./newTracksPlace";

describe("où entre un ajout (music.newTracksPlace, vague 4L L-8)", () => {
  it("« un ajout » — 0, ce que demande tout client depuis music.addOnTop — suit le réglage", () => {
    expect(entryPosition(0, undefined, "top")).toBe(0);
    expect(entryPosition(0, undefined, "bottom")).toBeUndefined();
  });

  it("sans position, la fin, quel que soit le réglage : « Dupliquer » ajoute par lots, un client d'avant aussi", () => {
    expect(entryPosition(undefined, undefined, "top")).toBeUndefined();
    expect(entryPosition(undefined, undefined, "bottom")).toBeUndefined();
  });

  it("une place imposée (« En tête » d'un menu) passe avant le réglage", () => {
    expect(entryPosition(undefined, "top", "bottom")).toBe(0);
    expect(entryPosition(0, "end", "top")).toBeUndefined();
  });

  it("une position DANS la playlist se garde telle quelle", () => {
    expect(entryPosition(3, undefined, "bottom")).toBe(3);
  });

  it("lit le réglage et la place sans rien deviner", () => {
    expect(parseNewTracks("bottom")).toBe("bottom");
    expect(parseNewTracks("fin")).toBeNull();
    expect(parseExplicitPlace(undefined)).toBeUndefined();
    expect(parseExplicitPlace("milieu")).toBeNull();
  });
});

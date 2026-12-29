import { describe, expect, it } from "vitest";
import { accountAccessActions, isPlaybackRoute } from "./accountAccessModel";

/**
 * Un compte désactivé ou hors de ses heures : la page remplace l'app, le lecteur
 * se ferme.
 */

describe("accès du compte sur le mobile", () => {
  it("les sorties de la page", () => {
    expect(accountAccessActions(false)).toEqual(["signOut", "changeServer"]);
    expect(accountAccessActions(true)[0]).toBe("switchProfile");
  });

  it("le lecteur, la bande-annonce et la lecture locale se ferment ; le reste demeure", () => {
    expect(isPlaybackRoute("/watch/abc")).toBe(true);
    expect(isPlaybackRoute("/trailer")).toBe(true);
    expect(isPlaybackRoute("/media/abc")).toBe(false);
    expect(isPlaybackRoute("/watchlist")).toBe(false);
  });
});

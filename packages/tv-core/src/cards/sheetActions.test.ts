import { describe, expect, it } from "vitest";
import { resolveCardOverlay, type CardOverlayVariant, type CardToggleStates } from "@tentacle-tv/shared";
import { recoKeyOf, sheetActionEntries } from "./sheetActions";

const NONE: CardToggleStates = { watchlist: false, favorite: false, watched: false };

function overlayOf(variant: CardOverlayVariant, inLibrary = true, playable = true) {
  return resolveCardOverlay({ variant, inLibrary, playable, rateable: true, offline: false });
}

const kinds = (variant: CardOverlayVariant, extra: { inLibrary?: boolean; playable?: boolean; dismissable?: boolean; providerFilterActive?: boolean } = {}) =>
  sheetActionEntries({
    overlay: overlayOf(variant, extra.inLibrary ?? true, extra.playable ?? true),
    states: NONE,
    inLibrary: extra.inLibrary ?? true,
    dismissable: extra.dismissable,
    providerFilterActive: extra.providerFilterActive,
  }).map((entry) => entry.kind);

describe("les gestes du volet", () => {
  it("affiche : la lecture, Ma liste → favori → vu, puis « Plus d'infos » au bout", () => {
    expect(kinds("poster")).toEqual(["play", "watchlist", "favorite", "watched", "details"]);
  });

  it("vignette : « Plus d'infos » vient du modèle partagé, une seule fois", () => {
    expect(kinds("landscape")).toEqual(["play", "watchlist", "favorite", "watched", "details"]);
  });

  it("tout titre que les recommandations savent nommer : « Ne plus me proposer » ferme la liste, une seule fois", () => {
    const whole = ["play", "watchlist", "favorite", "watched", "details", "dismiss"];
    expect(kinds("poster", { dismissable: true })).toEqual(whole);
    expect(kinds("landscape", { dismissable: true })).toEqual(whole);
    expect(kinds("reco", { dismissable: true })).toEqual(whole);
  });

  it("reco en bibliothèque : « Plus d'infos » AVANT « Ne plus me proposer »", () => {
    expect(kinds("reco")).toEqual(["play", "watchlist", "favorite", "watched", "details", "dismiss"]);
  });

  it("sous un filtre de plateformes, « Toutes les plateformes » au bout — d'une reco seulement", () => {
    expect(kinds("reco", { providerFilterActive: true })).toEqual(["play", "watchlist", "favorite", "watched", "details", "dismiss", "providersAll"]);
    expect(kinds("poster", { providerFilterActive: true })).toEqual(["play", "watchlist", "favorite", "watched", "details"]);
  });

  it("hors bibliothèque : ni bascules ni fiche, le refus seul", () => {
    expect(kinds("reco", { inLibrary: false })).toEqual(["dismiss"]);
  });

  it("rien à lire : pas de lecture, la fiche reste", () => {
    expect(kinds("poster", { playable: false })).toEqual(["watchlist", "favorite", "watched", "details"]);
  });

  it("dit d'où vient chaque ligne : le modèle partagé ou le salon", () => {
    const origins = sheetActionEntries({ overlay: overlayOf("reco"), states: NONE, inLibrary: true, providerFilterActive: true }).map((e) => `${e.kind}:${e.origin}`);
    expect(origins).toEqual(["play:model", "watchlist:model", "favorite:model", "watched:model", "details:salon", "dismiss:model", "providersAll:salon"]);
    expect(sheetActionEntries({ overlay: overlayOf("landscape"), states: NONE, inLibrary: true }).find((e) => e.kind === "details")?.origin).toBe("model");
  });

  it("dit l'état des bascules et le geste qu'elles feront", () => {
    const entries = sheetActionEntries({
      overlay: overlayOf("poster"),
      states: { watchlist: true, favorite: false, watched: false },
      inLibrary: true,
    });
    expect(entries[1]).toEqual({ kind: "watchlist", nameKey: "cards:sheet.watchlist", labelKey: "cards:removeFromWatchlist", active: true, origin: "model" });
    expect(entries[2]).toEqual({ kind: "favorite", nameKey: "cards:sheet.favorite", labelKey: "cards:addToFavorites", active: false, origin: "model" });
    expect(entries[4]).toEqual({ kind: "details", nameKey: "cards:sheet.details", labelKey: "cards:moreInfo", origin: "salon" });
  });

  it("une bascule garde son nom, qu'elle soit posée ou non", () => {
    const names = (watched: boolean) =>
      sheetActionEntries({ overlay: overlayOf("poster"), states: { ...NONE, watched }, inLibrary: true }).map((e) => e.nameKey);
    expect(names(true)).toEqual(names(false));
  });
});

describe("la clé d'un titre pour les recommandations", () => {
  it("film, série, et l'épisode par sa série", () => {
    expect(recoKeyOf({ mediaType: "movie", tmdbId: 603 })).toBe("movie:603");
    expect(recoKeyOf({ mediaType: "series", tmdbId: 1396 })).toBe("tv:1396");
    expect(recoKeyOf({ mediaType: "episode", tmdbId: 1396 })).toBe("tv:1396");
  });

  it("un titre inconnu de TMDB n'en a pas", () => {
    expect(recoKeyOf(null)).toBeNull();
    expect(recoKeyOf({ mediaType: "movie", tmdbId: 0 })).toBeNull();
  });
});

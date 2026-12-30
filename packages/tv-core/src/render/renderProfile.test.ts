import { describe, expect, it } from "vitest";
import { OPEN_CARD_HEIGHT } from "../cards/openCard";
import { RENDER_PROFILES, renderProfileOf } from "./renderProfile";

describe("le profil de rendu", () => {
  it("garde à l'Apple TV son rendu de référence : ombres du système, verre natif, rien d'Android", () => {
    expect(renderProfileOf("tvos")).toEqual({
      motion: true,
      travel: true,
      steadyMotion: false,
      nativeGlass: true,
      shadows: "layer",
      haloDrawScale: 0.25,
      halos: "svg",
      lights: "svg",
      svgBlur: "points",
      cardArtwork: { landscapeWidth: 640, posterHeight: 640 },
      stagedRows: false,
      recycleResultCards: false,
      holdUnderPanels: false,
      imageScale: 2,
      spinner: "system",
      cullOffscreen: false,
      nativeRecede: false,
      motionStyle: "full",
      cardFocus: "lift",
      ambient: "lights",
      ambientFollow: "focus",
      glass: "layered",
      gradients: "smooth",
      pageTransition: "fade",
      heroDelayFactor: 1,
      heroTextSwap: true,
    });
  });

  it("donne à Android TV un mouvement sans déplacement, des ombres en masque et jamais le verre natif", () => {
    const android = renderProfileOf("androidtv");
    expect(android.motion).toBe(true);
    // Un fondu, rien ne se déplace (« Mue TV »).
    expect(android.travel).toBe(false);
    expect(android.steadyMotion).toBe(true);
    expect(android.shadows).toBe("mask");
    expect(android.nativeGlass).toBe(false);
    expect(android.halos).toBe("mask");
    expect(android.lights).toBe("shader");
    expect(android.haloDrawScale).toBe(RENDER_PROFILES.tvos.haloDrawScale);
    expect(android.stagedRows).toBe(true);
    expect(android.recycleResultCards).toBe(true);
    expect(android.holdUnderPanels).toBe(true);
    expect(android.imageScale).toBe(1);
    expect(android.spinner).toBe("drawn");
    expect(android.cullOffscreen).toBe(true);
    expect(android.nativeRecede).toBe(true);
  });

  it("demande les images des cartes d'après leur taille à l'écran : ni étirées, ni bien plus grandes", () => {
    const poster = OPEN_CARD_HEIGHT.normal;
    const landscape = 414; // `TV_STAGE.card.landscape`
    // Android TV : un pixel par point, un vingtième de marge.
    const android = renderProfileOf("androidtv").cardArtwork;
    expect(android.posterHeight).toBeGreaterThanOrEqual(poster);
    expect(android.posterHeight).toBeLessThanOrEqual(poster * 1.05);
    expect(android.landscapeWidth).toBeGreaterThanOrEqual(landscape);
    expect(android.landscapeWidth).toBeLessThanOrEqual(landscape * 1.05);
    // Apple TV 4K : au moins les trois quarts de ses deux pixels par point.
    const tvos = renderProfileOf("tvos").cardArtwork;
    expect(tvos.posterHeight).toBeGreaterThanOrEqual(poster * 2 * 0.75);
    expect(tvos.landscapeWidth).toBeGreaterThanOrEqual(landscape * 2 * 0.75);
  });

  it("rend le profil le plus sobre à une plateforme inconnue", () => {
    expect(renderProfileOf("web")).toBe(RENDER_PROFILES.androidtv);
  });
});

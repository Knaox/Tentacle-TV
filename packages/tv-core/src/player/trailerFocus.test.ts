import { describe, expect, it } from "vitest";
import { TRAILER_BACK_KEY, TRAILER_CLOSE_KEY } from "./trailerChrome";
import {
  TRAILER_PLAYPAUSE_KEY, TRAILER_QUALITY_KEY, TRAILER_SUBTITLES_KEY, TRAILER_TIMELINE_KEY,
  rememberTrailerButton, trailerEntryKey, trailerFocusable, trailerFocusClaim, trailerNeighbor, trailerPanelReturnKey, trailerRowKeys, trailerStartClaim, trailerTargets,
  type TrailerFocusView,
} from "./trailerFocus";

const BOTH = { subtitles: true, quality: true };
const NONE = { subtitles: false, quality: false };
const view = (init: Partial<TrailerFocusView> = {}): TrailerFocusView => ({
  state: "playing", tools: BOTH, chromeShown: true, panel: null, ...init,
});

describe("les cibles et l'entrée", () => {
  it("en lecture : la barre, puis sa rangée — Lecture/Pause, les boutons présents, « Voir la fiche »", () => {
    expect(trailerTargets(view())).toEqual([
      TRAILER_TIMELINE_KEY, TRAILER_PLAYPAUSE_KEY, TRAILER_SUBTITLES_KEY, TRAILER_QUALITY_KEY, TRAILER_CLOSE_KEY,
    ]);
    expect(trailerTargets(view({ tools: { subtitles: false, quality: true } }))).toEqual([
      TRAILER_TIMELINE_KEY, TRAILER_PLAYPAUSE_KEY, TRAILER_QUALITY_KEY, TRAILER_CLOSE_KEY,
    ]);
  });

  it("sans la capacité du serveur (rien à choisir) : la barre, la pause, la fiche — avancer et reculer restent", () => {
    expect(trailerTargets(view({ tools: NONE }))).toEqual([TRAILER_TIMELINE_KEY, TRAILER_PLAYPAUSE_KEY, TRAILER_CLOSE_KEY]);
  });

  it("hors lecture, la sortie seule", () => {
    expect(trailerTargets(view({ state: "loading" }))).toEqual([TRAILER_BACK_KEY]);
    expect(trailerTargets(view({ state: "unavailable" }))).toEqual([TRAILER_BACK_KEY]);
  });

  it("le premier focus : la sortie au chargement ou sans rien d'autre ; en lecture, Lecture/Pause ; estompé, la barre", () => {
    expect(trailerEntryKey(view({ state: "loading" }))).toBe(TRAILER_BACK_KEY);
    expect(trailerEntryKey(view({ state: "unavailable" }))).toBe(TRAILER_BACK_KEY);
    expect(trailerEntryKey(view())).toBe(TRAILER_PLAYPAUSE_KEY);
    expect(trailerEntryKey(view({ tools: NONE }))).toBe(TRAILER_PLAYPAUSE_KEY);
    expect(trailerEntryKey(view({ chromeShown: false }))).toBe(TRAILER_TIMELINE_KEY);
  });

  it("la lecture commence : l'entrée se réclame, même depuis la sortie du chargement", () => {
    expect(trailerStartClaim("loading", view())).toBe(TRAILER_PLAYPAUSE_KEY);
    expect(trailerStartClaim(null, view({ chromeShown: false }))).toBe(TRAILER_TIMELINE_KEY);
    expect(trailerFocusable(TRAILER_CLOSE_KEY, view())).toBe(true);
  });

  it("rien à réclamer pendant la lecture, hors lecture, ou panneau ouvert", () => {
    expect(trailerStartClaim("playing", view())).toBeNull();
    expect(trailerStartClaim("loading", view({ state: "unavailable" }))).toBeNull();
    expect(trailerStartClaim("loading", view({ panel: "quality" }))).toBeNull();
  });
});

describe("ce qui se focalise", () => {
  it("chrome affiché : toutes les cibles montées", () => {
    for (const key of trailerTargets(view())) expect(trailerFocusable(key, view())).toBe(true);
  });

  it("chrome estompé : la barre seule — ce qu'on ne voit pas ne se focalise pas", () => {
    const dim = view({ chromeShown: false });
    expect(trailerFocusable(TRAILER_TIMELINE_KEY, dim)).toBe(true);
    for (const key of [TRAILER_CLOSE_KEY, TRAILER_PLAYPAUSE_KEY, TRAILER_SUBTITLES_KEY, TRAILER_QUALITY_KEY]) expect(trailerFocusable(key, dim)).toBe(false);
  });

  it("un bouton absent, ou un panneau ouvert : rien sur l'écran", () => {
    expect(trailerFocusable(TRAILER_QUALITY_KEY, view({ tools: NONE }))).toBe(false);
    for (const key of trailerTargets(view())) expect(trailerFocusable(key, view({ panel: "subtitles" }))).toBe(false);
  });
});

describe("les réclamations", () => {
  it("le chrome s'estompe sur un bouton : la barre reprend le focus (OK puis OK)", () => {
    expect(trailerFocusClaim(view({ chromeShown: false }), TRAILER_SUBTITLES_KEY)).toBe(TRAILER_TIMELINE_KEY);
    expect(trailerFocusClaim(view({ chromeShown: false }), TRAILER_CLOSE_KEY)).toBe(TRAILER_TIMELINE_KEY);
    expect(trailerFocusClaim(view({ chromeShown: false }), TRAILER_TIMELINE_KEY)).toBeNull();
  });

  it("un focus perdu ou sur une cible disparue : l'entrée ; un focus valable reste", () => {
    expect(trailerFocusClaim(view(), null)).toBe(TRAILER_PLAYPAUSE_KEY);
    expect(trailerFocusClaim(view({ state: "unavailable" }), TRAILER_TIMELINE_KEY)).toBe(TRAILER_BACK_KEY);
    expect(trailerFocusClaim(view({ tools: NONE }), TRAILER_QUALITY_KEY)).toBe(TRAILER_PLAYPAUSE_KEY);
    expect(trailerFocusClaim(view(), TRAILER_QUALITY_KEY)).toBeNull();
  });

  it("panneau ouvert : la feuille a la main", () => {
    expect(trailerFocusClaim(view({ panel: "quality" }), "trailerQuality:list:720")).toBeNull();
  });

  it("un panneau refermé rend le focus à son bouton, si le chrome est là", () => {
    expect(trailerPanelReturnKey("subtitles", true)).toBe(TRAILER_SUBTITLES_KEY);
    expect(trailerPanelReturnKey("quality", true)).toBe(TRAILER_QUALITY_KEY);
    expect(trailerPanelReturnKey("quality", false)).toBeNull();
  });
});

describe("les voisins", () => {
  it("la barre garde ←/→ (la vidéo) ; ↓ retrouve le dernier bouton, sinon Lecture/Pause ; rien au-dessus", () => {
    expect(trailerNeighbor(TRAILER_TIMELINE_KEY, "gauche", view())).toBe("stay");
    expect(trailerNeighbor(TRAILER_TIMELINE_KEY, "droite", view())).toBe("stay");
    expect(trailerNeighbor(TRAILER_TIMELINE_KEY, "haut", view())).toBe("stay");
    expect(trailerNeighbor(TRAILER_TIMELINE_KEY, "bas", view())).toBe(TRAILER_PLAYPAUSE_KEY);
    expect(trailerNeighbor(TRAILER_TIMELINE_KEY, "bas", view(), TRAILER_QUALITY_KEY)).toBe(TRAILER_QUALITY_KEY);
    // Un bouton disparu ne se retrouve pas.
    expect(trailerNeighbor(TRAILER_TIMELINE_KEY, "bas", view({ tools: NONE }), TRAILER_QUALITY_KEY)).toBe(TRAILER_PLAYPAUSE_KEY);
  });

  it("chrome estompé : ↓ depuis la barre ne mène nulle part (il rallume le chrome)", () => {
    expect(trailerNeighbor(TRAILER_TIMELINE_KEY, "bas", view({ chromeShown: false }))).toBe("stay");
  });

  it("la rangée : de l'un à l'autre à l'horizontale, la barre en haut, rien en bas", () => {
    expect(trailerNeighbor(TRAILER_PLAYPAUSE_KEY, "droite", view())).toBe(TRAILER_SUBTITLES_KEY);
    expect(trailerNeighbor(TRAILER_SUBTITLES_KEY, "droite", view())).toBe(TRAILER_QUALITY_KEY);
    expect(trailerNeighbor(TRAILER_QUALITY_KEY, "droite", view())).toBe(TRAILER_CLOSE_KEY);
    expect(trailerNeighbor(TRAILER_CLOSE_KEY, "gauche", view({ tools: NONE }))).toBe(TRAILER_PLAYPAUSE_KEY);
    expect(trailerNeighbor(TRAILER_PLAYPAUSE_KEY, "gauche", view())).toBe("stay");
    expect(trailerNeighbor(TRAILER_CLOSE_KEY, "droite", view())).toBe("stay");
    for (const key of [TRAILER_PLAYPAUSE_KEY, TRAILER_QUALITY_KEY, TRAILER_CLOSE_KEY]) {
      expect(trailerNeighbor(key, "haut", view())).toBe(TRAILER_TIMELINE_KEY);
      expect(trailerNeighbor(key, "bas", view())).toBe("stay");
    }
  });

  it("hors lecture, ou une clé inconnue : on reste", () => {
    expect(trailerNeighbor(TRAILER_BACK_KEY, "haut", view({ state: "unavailable" }))).toBe("stay");
    expect(trailerNeighbor("ailleurs", "bas", view())).toBe("stay");
  });
});

describe("de l'attente à la lecture", () => {
  it("BAS depuis la barre mène à Lecture/Pause : le bouton de l'attente n'est pas un bouton visité de la rangée", () => {
    for (const state of ["loading", "unavailable"] as const) {
      const waited = trailerEntryKey(view({ state }));
      expect(trailerRowKeys(view().tools)).not.toContain(waited);
      expect(trailerNeighbor(TRAILER_TIMELINE_KEY, "bas", view(), waited)).toBe(TRAILER_PLAYPAUSE_KEY);
    }
  });

  it("le parcours entier : l'attente ne laisse pas de trace, une vraie visite de « Voir la fiche » si", () => {
    const visit = (keys: string[]) => keys.reduce<string | null>(rememberTrailerButton, null);
    const start = visit([trailerEntryKey(view({ state: "loading" })), trailerEntryKey(view({ chromeShown: false }))]);
    expect(start).toBeNull();
    expect(trailerNeighbor(TRAILER_TIMELINE_KEY, "bas", view(), start)).toBe(TRAILER_PLAYPAUSE_KEY);
    expect(visit([TRAILER_BACK_KEY, TRAILER_CLOSE_KEY, TRAILER_TIMELINE_KEY])).toBe(TRAILER_CLOSE_KEY);
  });
});

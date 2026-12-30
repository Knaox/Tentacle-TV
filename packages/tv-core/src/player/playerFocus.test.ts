import { describe, expect, it } from "vitest";
import {
  barBridgeTarget, episodesEntryKey, exitLocked, PLAYER_BAR_KEY, PLAYER_OSD_KEYS, PLAYER_SCREEN_ENTRIES, panelOpener, panelReturnTarget, playerFocusClaims,
  preferredFocusOf, rememberRowKey, sheetEntryKey, skipIslandGuides, skipPillFocus,
} from "./playerFocus";
import { playerBackgroundFocus, playerChromeVisibility, playerOpened, type PlayerChromeState } from "./playerStage";
import { activatesTroublePanel, troubleLeaveReturnsToOsd } from "./troublePanel";

describe("la pilule de saut et le focus", () => {
  it("un passage automatique non refusé prend le focus sur « Masquer »", () => {
    const pill = skipPillFocus({ overlay: { kind: "skip", auto: true, dismissible: true }, pillShown: true, showSettings: false });
    expect(pill).toEqual({ refusable: true, grabs: true });
    expect(preferredFocusOf("player:skip-dismiss", { ...pill, failed: false, sheetEntryKey: null })).toBe(true);
    expect(preferredFocusOf("player:skip", { ...pill, failed: false, sheetEntryKey: null })).toBe(false);
  });

  it("un passage à demander prend le focus sur « Passer » ; en sourdine, ou sous la feuille, il ne le prend pas", () => {
    const manual = skipPillFocus({ overlay: { kind: "skip", auto: false, dismissible: true }, pillShown: true, showSettings: false });
    expect(manual).toEqual({ refusable: false, grabs: true });
    expect(preferredFocusOf("player:skip", { ...manual, failed: false, sheetEntryKey: null })).toBe(true);
    expect(skipPillFocus({ overlay: { kind: "skip", auto: true, dismissible: false }, pillShown: true, showSettings: false }).grabs).toBe(false);
    expect(skipPillFocus({ overlay: { kind: "nextButton", dismissible: true }, pillShown: true, showSettings: true }).grabs).toBe(false);
  });

  it("l'îlot retient le focus pendant un passage automatique, habillage caché ; ses sorties avec l'habillage", () => {
    expect(skipIslandGuides({ refusable: true, overlayVisible: false, islandFocused: true })).toEqual({ trap: true, exits: false });
    expect(skipIslandGuides({ refusable: true, overlayVisible: true, islandFocused: true })).toEqual({ trap: false, exits: true });
    expect(skipIslandGuides({ refusable: false, overlayVisible: true, islandFocused: false })).toEqual({ trap: false, exits: false });
  });
});

describe("les entrées et les sorties", () => {
  it("l'ouverture : « Retour », ou « Réessayer » après un échec ; carte, fin et feuille réclament leur entrée", () => {
    const claims = playerFocusClaims({ loading: true, failed: false, upNextShown: false, endShown: true, sheetEntryKey: "tracks:audio:2" });
    expect(claims).toEqual([
      { key: "loading:back", active: true }, { key: "upnext:play", active: false },
      { key: "end:play", active: true }, { key: "tracks:audio:2", active: true }, { key: null, active: false },
    ]);
    expect(playerFocusClaims({ loading: true, failed: true, upNextShown: false, endShown: false, sheetEntryKey: null })[0]).toEqual({ key: "loading:retry", active: true });
  });

  it("une sortie reste verrouillée tant que l'entrée de son écran n'a pas eu le focus", () => {
    expect(exitLocked(true, false)).toBe(true);
    expect(exitLocked(true, true)).toBe(false);
    expect(exitLocked(false, false)).toBe(false);
  });

  it("la feuille entre par l'option retenue, sinon la première ; une liste vide laisse sa place à la suivante", () => {
    expect(sheetEntryKey("tracks", [{ column: "audio", options: [{ key: "0" }, { key: "1", selected: true }] }])).toBe("tracks:audio:1");
    expect(sheetEntryKey("settings", [{ column: "quality", options: [{ key: "original" }] }])).toBe("settings:quality:original");
    expect(sheetEntryKey("tracks", [
      { column: "audio", options: [] }, { column: "subtitle", options: [{ key: "-1" }, { key: "3", selected: true }] },
    ])).toBe("tracks:subtitle:3");
    expect(sheetEntryKey("tracks", [{ column: "audio", options: [] }])).toBeNull();
  });

  it("les épisodes entrent par l'épisode en cours, sinon la première ligne", () => {
    expect(episodesEntryKey(true, ["a", "b", "c"], "c")).toBe("episodes:episode:2");
    expect(episodesEntryKey(true, ["a", "b"], "z")).toBe("episodes:episode:0");
    expect(episodesEntryKey(true, undefined, "a")).toBeNull();
    expect(episodesEntryKey(false, ["a"], "a")).toBeNull();
  });
});

describe("la barre et sa rangée", () => {
  it("la barre est une cible de l'habillage, comme les commandes ; aucune croix", () => {
    expect(Object.keys(PLAYER_OSD_KEYS)).toContain(PLAYER_BAR_KEY);
    expect(Object.keys(PLAYER_OSD_KEYS)).not.toContain("player:back");
  });

  it("BAS depuis la barre rend la dernière commande visitée, Lecture/Pause sinon", () => {
    expect(barBridgeTarget(PLAYER_BAR_KEY, null)).toBe("player:playpause");
    const row = ["player:playpause", "player:tracks", PLAYER_BAR_KEY].reduce<string | null>(rememberRowKey, null);
    expect(row).toBe("player:tracks");
    expect(barBridgeTarget(PLAYER_BAR_KEY, row)).toBe("player:tracks");
  });

  it("d'ailleurs, le pont n'existe pas : HAUT depuis une commande rejoint la barre", () => {
    expect(barBridgeTarget("player:tracks", "player:tracks")).toBeNull();
    expect(barBridgeTarget("player:skip", null)).toBeNull();
    expect(barBridgeTarget(null, null)).toBeNull();
    // Ce qui n'est pas de la rangée ne s'y retient pas.
    expect(rememberRowKey("player:tracks", "player:skip")).toBe("player:tracks");
  });

  it("l'ouverture ne laisse pas de trace : « Retour » pendant « Préparation… » n'est pas une commande visitée", () => {
    const row = Object.values(PLAYER_SCREEN_ENTRIES).flat().reduce<string | null>(rememberRowKey, null);
    expect(row).toBeNull();
    expect(barBridgeTarget(PLAYER_BAR_KEY, row)).toBe("player:playpause");
  });
});

describe("le retour d'un panneau", () => {
  it("rend le focus au bouton du dernier panneau ouvert, si l'habillage est là", () => {
    let opener = panelOpener({ showSettings: true, showEpisodes: false, sheetOpener: "player:settings", previous: null });
    expect(opener).toBe("player:settings");
    opener = panelOpener({ showSettings: false, showEpisodes: false, sheetOpener: "player:tracks", previous: opener });
    expect(panelReturnTarget(opener, true)).toBe("player:settings");
    expect(panelReturnTarget(opener, false)).toBeNull();
    expect(panelOpener({ showSettings: false, showEpisodes: true, sheetOpener: "player:tracks", previous: null })).toBe("player:episodes");
  });
});

describe("l'écran d'ouverture", () => {
  const opening = { hasStream: true, hasStarted: false, hasError: false, failed: false };

  it("se retire à la première image, ou devant une erreur qui se dit sur l'habillage", () => {
    expect(playerOpened(opening)).toBe(false);
    expect(playerOpened({ ...opening, hasStarted: true })).toBe(true);
    expect(playerOpened({ ...opening, hasError: true })).toBe(true);
    expect(playerOpened({ ...opening, hasStream: false, hasError: true })).toBe(false);
  });

  it("reste devant une ouverture échouée : l'erreur ne rend pas le focus à l'habillage caché dessous", () => {
    expect(playerOpened({ ...opening, hasError: true, failed: true })).toBe(false);
    // Une erreur en pleine lecture n'est pas un échec d'ouverture.
    expect(playerOpened({ ...opening, hasStarted: true, hasError: true, failed: true })).toBe(true);
  });
});

describe("ce que l'habillage montre, et le fond", () => {
  const base: PlayerChromeState = {
    playing: true, overlayVisible: false, pinned: false, scrubbing: false, autoPlayActive: false, panelShown: false,
    endScreenShown: false, troubleCovers: false, skipShown: false, upNextShown: false,
  };

  it("la pause épingle l'habillage hors défilement ; la carte « À suivre » le tait", () => {
    expect(playerChromeVisibility({ ...base, pinned: true }).osdShown).toBe(true);
    expect(playerChromeVisibility({ ...base, pinned: true, scrubbing: true }).osdShown).toBe(false);
    expect(playerChromeVisibility({ ...base, overlayVisible: true, autoPlayActive: true }).osdVisible).toBe(false);
  });

  it("ce qui recouvre fait taire la pilule et la carte", () => {
    expect(playerChromeVisibility({ ...base, skipShown: true }).pillShown).toBe(true);
    expect(playerChromeVisibility({ ...base, skipShown: true, panelShown: true }).pillShown).toBe(false);
    expect(playerChromeVisibility({ ...base, upNextShown: true, playing: false }).upNextShown).toBe(false);
  });

  it("le fond tient le focus habillage caché, rien par-dessus ; il ne le réclame pas sous une pilule", () => {
    const state = { loading: false, overlayVisible: false, pinned: false, scrubbing: false, showSettings: false, showEpisodes: false, autoPlayActive: false, troubleCovers: false, overlayKind: "none" };
    expect(playerBackgroundFocus(state)).toEqual({ panelOpen: false, focusable: true, claims: true });
    expect(playerBackgroundFocus({ ...state, overlayKind: "skip" }).claims).toBe(false);
    expect(playerBackgroundFocus({ ...state, loading: true }).focusable).toBe(false);
    expect(playerBackgroundFocus({ ...state, autoPlayActive: true })).toEqual({ panelOpen: true, focusable: false, claims: false });
    expect(playerBackgroundFocus({ ...state, pinned: true, scrubbing: true }).focusable).toBe(true);
  });
});

describe("le message-outil", () => {
  it("s'active au premier APPUI — jamais par le pavé, ni Retour", () => {
    expect(activatesTroublePanel({ type: "select" })).toBe(true);
    expect(activatesTroublePanel({ type: "playPause" })).toBe(true);
    expect(activatesTroublePanel({ type: "move", direction: "bas" })).toBe(true);
    expect(activatesTroublePanel({ type: "hold", key: "select", phase: "start" })).toBe(true);
    expect(activatesTroublePanel({ type: "hold", key: "droite", phase: "start" })).toBe(false);
    expect(activatesTroublePanel({ type: "retour" })).toBe(false);
    expect(activatesTroublePanel({ type: "drag", phase: "start", x: 0, y: 0, vx: 0, vy: 0 })).toBe(false);
    expect(activatesTroublePanel({ type: "swipe", direction: "gauche" })).toBe(false);
  });

  it("rend le focus à l'habillage en partant, s'il le tenait et que l'habillage est là", () => {
    expect(troubleLeaveReturnsToOsd("trouble:retry", true)).toBe(true);
    expect(troubleLeaveReturnsToOsd("trouble:retry", false)).toBe(false);
    expect(troubleLeaveReturnsToOsd("player:playpause", true)).toBe(false);
  });
});

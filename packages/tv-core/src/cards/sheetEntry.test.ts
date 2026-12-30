import { describe, expect, it } from "vitest";
import {
  SHEET_GUIDE_MEMORY,
  absentSheetEntry,
  firstGestureOf,
  sheetActionsTarget,
  sheetEntryNow,
  sheetEntryOf,
  sheetLockKeys,
  sheetNeedsClose,
  sheetRatingOf,
  sheetScaleTarget,
} from "./sheetEntry";
import { SCALE_FOCUS_KEYS, isSheetGuardedKey, scaleAimOf, scaleFocusKey, sheetActionKey } from "./sheetKeys";

const GESTURES = [{ kind: "play" }, { kind: "watchlist" }, { kind: "favorite" }];

describe("les clés du volet", () => {
  it("nomment chaque cran, le retrait et les gestes", () => {
    expect(scaleFocusKey(7)).toBe("sheet:scale:7");
    expect(scaleFocusKey(null)).toBe("sheet:scale:remove");
    expect(sheetActionKey("watched")).toBe("sheet:action:watched");
    expect(SCALE_FOCUS_KEYS).toHaveLength(11);
    expect(SCALE_FOCUS_KEYS[10]).toBe("sheet:scale:remove");
  });

  it("relisent ce que vise une clé de l'échelle, et rien d'autre", () => {
    expect(scaleAimOf("sheet:scale:3")).toBe(3);
    expect(scaleAimOf("sheet:scale:remove")).toBe("remove");
    expect(scaleAimOf("sheet:scale:11")).toBeNull();
    expect(scaleAimOf("sheet:scale:2.5")).toBeNull();
    expect(scaleAimOf("sheet:action:play")).toBeNull();
    expect(scaleAimOf(null)).toBeNull();
  });

  it("gardent l'échelle, les gestes et « Fermer » contre le clic fantôme, pas les groupes", () => {
    expect(isSheetGuardedKey("sheet:scale:5")).toBe(true);
    expect(isSheetGuardedKey("sheet:scale:remove")).toBe(true);
    expect(isSheetGuardedKey("sheet:action:play")).toBe(true);
    expect(isSheetGuardedKey("sheet:close")).toBe(true);
    expect(isSheetGuardedKey("sheet:scale")).toBe(false);
    expect(isSheetGuardedKey("sheet:actions")).toBe(false);
    expect(isSheetGuardedKey("sheet:season:2")).toBe(false);
  });
});

describe("l'entrée du volet", () => {
  it("se pose sur la note posée", () => {
    expect(sheetEntryOf({ current: 7 }, GESTURES)).toBe("sheet:scale:7");
  });

  it("sans note posée, sur 5/10 — jamais un bout de l'échelle", () => {
    expect(sheetEntryOf({ current: null }, GESTURES)).toBe("sheet:scale:5");
  });

  it("attend tant que la note se résout", () => {
    expect(sheetEntryOf({ current: null, pending: true }, GESTURES)).toBeNull();
    expect(sheetEntryOf({ current: 4, pending: true }, GESTURES)).toBeNull();
  });

  it("sans note possible, sur le premier geste, sinon « Fermer »", () => {
    expect(sheetEntryOf(null, GESTURES)).toBe("sheet:action:play");
    expect(sheetEntryOf(undefined, [])).toBe("sheet:close");
    expect(firstGestureOf([])).toBe("sheet:close");
  });

  it("le filet écoulé, tombe sur le premier geste même si la note se résout encore", () => {
    expect(sheetEntryNow({ current: null, pending: true }, GESTURES, false)).toBeNull();
    expect(sheetEntryNow({ current: null, pending: true }, GESTURES, true)).toBe("sheet:action:play");
    expect(sheetEntryNow({ current: 8 }, GESTURES, true)).toBe("sheet:scale:8");
  });

  it("d'un titre absent : attend son état ou le filet, puis « Demander », sinon « Fermer »", () => {
    expect(absentSheetEntry([{ kind: "request" }], false, false)).toBeNull();
    expect(absentSheetEntry([{ kind: "request" }], true, false)).toBe("sheet:action:request");
    expect(absentSheetEntry([], false, true)).toBe("sheet:close");
  });

  it("« Fermer » n'est là que lorsqu'on y entre : un volet qui a une note ou un geste n'en a pas", () => {
    expect(sheetNeedsClose(sheetEntryOf(null, []))).toBe(true);
    expect(sheetNeedsClose(sheetEntryOf(null, GESTURES))).toBe(false);
    expect(sheetNeedsClose(sheetEntryOf({ current: null }, []))).toBe(false);
    expect(sheetNeedsClose(null)).toBe(false);
  });

  it("la note seule qui tarde : le volet se présente quand même, et « Fermer » y est", () => {
    expect(sheetNeedsClose(sheetEntryNow({ current: null, pending: true }, [], true))).toBe(true);
  });

  it("verrouille toutes les cibles du volet, « Fermer » comprise", () => {
    const keys = sheetLockKeys(GESTURES);
    expect(keys).toHaveLength(11 + 3 + 1);
    expect(keys.slice(11)).toEqual(["sheet:action:play", "sheet:action:watchlist", "sheet:action:favorite", "sheet:close"]);
  });
});

describe("la note du volet", () => {
  const known = { target: true, resolving: false, itemLoading: false };

  it("est la note posée, ou aucune, une fois sa cible et la liste des notes connues", () => {
    expect(sheetRatingOf({ ...known, score: 7 })).toEqual({ current: 7, pending: false });
    expect(sheetRatingOf({ ...known, score: null })).toEqual({ current: null, pending: false });
  });

  it("attend la liste des notes", () => {
    expect(sheetRatingOf({ ...known, score: undefined })).toEqual({ current: null, pending: true });
  });

  it("attend sa cible : « pas encore su » n'est pas « non notable »", () => {
    expect(sheetRatingOf({ target: false, resolving: true, itemLoading: false, score: null })).toEqual({ current: null, pending: true });
    expect(sheetRatingOf({ target: false, resolving: false, itemLoading: true, score: 6 })).toEqual({ current: 6, pending: true });
  });

  it("n'existe pas quand rien ne se note", () => {
    expect(sheetRatingOf({ target: false, resolving: false, itemLoading: false, score: undefined })).toBeNull();
  });
});

describe("les guides des deux groupes", () => {
  it("l'échelle mène au cran retenu : la note posée, sinon 5", () => {
    expect(sheetScaleTarget({ current: 9 })).toBe("sheet:scale:9");
    expect(sheetScaleTarget({ current: null })).toBe("sheet:scale:5");
    expect(sheetScaleTarget(null)).toBe("sheet:scale:5");
  });

  it("BAS depuis l'échelle entre toujours par le premier geste de la liste", () => {
    expect(sheetActionsTarget(GESTURES)).toBe("sheet:action:play");
    expect(sheetActionsTarget([])).toBeNull();
    expect(SHEET_GUIDE_MEMORY).toEqual({ scale: false, actions: false });
  });
});

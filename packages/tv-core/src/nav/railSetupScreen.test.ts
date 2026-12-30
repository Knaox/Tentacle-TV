import { describe, expect, it } from "vitest";

import {
  RAIL_SETUP_ACTIONS_ENTRY,
  RAIL_SETUP_CONTINUE_KEY,
  RAIL_SETUP_SKIP_KEY,
  railSetupBackAction,
  isRailSetupActionKey,
  railSetupEntryKey,
  railSetupLibraryKeys,
  railSetupRowKey,
} from "./railSetupScreen";
import {
  RAIL_SETUP_APPLY_DECLINE_KEY,
  railSetupAfterContinue,
  railSetupApplyDue,
  railSetupApplyEnabled,
  railSetupApplyEntryKey,
  railSetupApplyTileKey,
  isRailSetupApplyActionKey,
  railSetupApplyActionsEntry,
  railSetupGuardedKeys,
  toggleRailSetupTarget,
} from "./railSetupApply";

const FULL = ["Recommendations", "Library_a", "Watchlist", "Library_b", "Favorites", "Library_c"];

describe("railSetupLibraryKeys — la liste ne montre que les bibliothèques", () => {
  it("dans l'ordre de la barre, sans Pour vous, Ma liste ni Favoris", () => {
    expect(railSetupLibraryKeys(FULL)).toEqual(["Library_a", "Library_b", "Library_c"]);
  });
});

describe("railSetupEntryKey — le focus d'entrée", () => {
  it("la première bibliothèque, jamais « Passer »", () => {
    expect(railSetupEntryKey(3)).toBe(railSetupRowKey(0));
    expect(railSetupEntryKey(0)).toBe(RAIL_SETUP_CONTINUE_KEY);
  });
});

describe("le pied — « Continuer » d'abord", () => {
  it("BAS depuis la liste entre par l'action principale, jamais par « Passer »", () => {
    expect(RAIL_SETUP_ACTIONS_ENTRY).toBe(RAIL_SETUP_CONTINUE_KEY);
    expect(isRailSetupActionKey(RAIL_SETUP_SKIP_KEY)).toBe(true);
    expect(isRailSetupActionKey(railSetupRowKey(0))).toBe(false);
  });
});

describe("railSetupBackAction — Retour", () => {
  it("passe (liste) ou décline (étape du propriétaire)", () => {
    expect(railSetupBackAction("libraries")).toBe("skip");
    expect(railSetupBackAction("apply")).toBe("decline");
  });
});

describe("l'étape du propriétaire", () => {
  it("due dès qu'il y a un autre profil à qui appliquer (les cibles du propriétaire)", () => {
    expect(railSetupApplyDue(2)).toBe(true);
    expect(railSetupApplyDue(0)).toBe(false);
    expect(railSetupAfterContinue(true)).toBe("apply");
    expect(railSetupAfterContinue(false)).toBe("done");
  });

  it("cocher garde l'ordre de la rangée ; « Appliquer » attend un premier profil", () => {
    const order = ["u1", "u2", "u3"];
    const one = toggleRailSetupTarget([], "u3", order);
    const two = toggleRailSetupTarget(one, "u1", order);
    expect(two).toEqual(["u1", "u3"]);
    expect(toggleRailSetupTarget(two, "u3", order)).toEqual(["u1"]);
    expect(railSetupApplyEnabled([])).toBe(false);
    expect(railSetupApplyEnabled(["u1"])).toBe(true);
  });

  it("BAS depuis les profils : « Appliquer » s'il est permis, sinon « Non merci »", () => {
    expect(railSetupApplyActionsEntry(true)).toBe("railSetup:applyConfirm");
    expect(railSetupApplyActionsEntry(false)).toBe(RAIL_SETUP_APPLY_DECLINE_KEY);
    expect(isRailSetupApplyActionKey(RAIL_SETUP_APPLY_DECLINE_KEY)).toBe(true);
    expect(isRailSetupApplyActionKey(railSetupApplyTileKey(0))).toBe(false);
  });

  it("le focus d'entrée est le premier profil", () => {
    expect(railSetupApplyEntryKey(2)).toBe(railSetupApplyTileKey(0));
    expect(railSetupApplyEntryKey(0)).toBe(RAIL_SETUP_APPLY_DECLINE_KEY);
  });
});

describe("railSetupGuardedKeys — le clic fantôme", () => {
  it("garde chaque cible de la page, lignes, pied et étape du propriétaire", () => {
    const guarded = railSetupGuardedKeys();
    for (const key of [railSetupRowKey(0), railSetupRowKey(42), RAIL_SETUP_CONTINUE_KEY, RAIL_SETUP_SKIP_KEY, railSetupApplyTileKey(0), RAIL_SETUP_APPLY_DECLINE_KEY]) {
      expect(guarded).toContain(key);
    }
  });
});

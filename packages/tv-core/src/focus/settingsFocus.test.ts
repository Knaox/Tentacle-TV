import { describe, expect, it } from "vitest";
import {
  NAV_SETTINGS_AFTER_SHOW_ALL,
  NAV_SETTINGS_LOCKED_KEYS,
  NAV_SETTINGS_SHOW_ALL_KEY,
  SETTINGS_DEFAULT_TAB,
  SETTINGS_PIN_KEY,
  navSettingsPress,
  navSettingsRowKey,
  settingsChoiceEntryIndex,
  settingsChoiceKey,
  settingsLicenseBlockKey,
  settingsLicenseKey,
  settingsEntryKey,
  SETTINGS_TAB_BURST_MS,
  SETTINGS_TAB_SETTLE_MS,
  settingsRowKey,
  settingsTabDelay,
  settingsTabOnFocus,
  settingsThemeKey,
} from "./settingsFocus";
import { startArrange } from "../nav/arrange";

describe("onglets des réglages", () => {
  it("l'entrée et la colonne visent l'onglet AFFICHÉ ; Compte par défaut", () => {
    expect(settingsEntryKey("navigation")).toBe("settings:tab:navigation");
    expect(settingsEntryKey(SETTINGS_DEFAULT_TAB)).toBe("settings:tab:account");
  });

  it("passer sur une rubrique la montre ; celle qui l'est déjà, et tout autre élément, ne changent rien", () => {
    const tabs = ["account", "playback", "languages"] as const;
    expect(settingsTabOnFocus("settings:tab:playback", "account", tabs)).toBe("playback");
    expect(settingsTabOnFocus("settings:tab:account", "account", tabs)).toBeNull();
    expect(settingsTabOnFocus("settings:tab:home", "account", tabs)).toBeNull();
    for (const key of ["settings:preset", "nav:Settings", "settings:choice:1"]) expect(settingsTabOnFocus(key, "account", tabs), key).toBeNull();
  });
});

describe("montrer la rubrique visée", () => {
  it("aussitôt après un appui, au repos pendant une flèche tenue", () => {
    expect(settingsTabDelay(5_000, null)).toBe(0);
    expect(settingsTabDelay(5_000, 5_000 - SETTINGS_TAB_BURST_MS)).toBe(0);
    expect(settingsTabDelay(5_000, 4_900)).toBe(SETTINGS_TAB_SETTLE_MS);
  });
});

describe("liste de choix", () => {
  it("s'ouvre sur la valeur retenue, sinon sur la première", () => {
    expect(settingsChoiceEntryIndex(["fr", "en", "auto"], "auto")).toBe(2);
    expect(settingsChoiceEntryIndex(["fr", "en"], "de")).toBe(0);
    expect(settingsChoiceEntryIndex(["fr", "en"], undefined)).toBe(0);
    expect(settingsChoiceKey(2)).toBe("settings:choice:2");
    expect(settingsLicenseKey(0)).toBe("settings:license:0");
    expect(settingsLicenseBlockKey(3)).toBe("settings:licenseBlock:3");
  });
});

describe("Réglages › Navigation", () => {
  it("les lignes, et ce qui se verrouille pendant un déplacement : les boutons sous la liste", () => {
    expect(navSettingsRowKey(3)).toBe("settings:nav:3");
    expect(NAV_SETTINGS_LOCKED_KEYS).toEqual(["settings:nav:applyProfiles", "settings:nav:resetOrder", "settings:nav:showAll"]);
  });

  it("« Tout afficher » disparaît sous le doigt : le focus passe à un bouton qui reste", () => {
    expect(NAV_SETTINGS_AFTER_SHOW_ALL).toBe("settings:nav:resetOrder");
    expect(NAV_SETTINGS_AFTER_SHOW_ALL).not.toBe(NAV_SETTINGS_SHOW_ALL_KEY);
  });

  it("OK masque ou montre ; pendant un déplacement, il pose la ligne soulevée et ne masque rien", () => {
    expect(navSettingsPress(null, "Watchlist")).toBe("toggle");
    const moving = startArrange("Watchlist", ["Watchlist", "Favorites"], 0);
    expect(navSettingsPress(moving, "Watchlist")).toBe("drop");
    expect(navSettingsPress(moving, "Favorites")).toBe("none");
  });
});

describe("une ligne par réglage", () => {
  it("sa clé dit le réglage ; le code PIN n'en a qu'une", () => {
    expect(settingsRowKey("cardSize")).toBe("settings:cardSize");
    expect(SETTINGS_PIN_KEY).toBe("settings:pin");
    expect(settingsThemeKey("lagoon")).toBe("settings:theme:lagoon");
  });
});

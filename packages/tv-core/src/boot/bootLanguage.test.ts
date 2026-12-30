import { describe, expect, it } from "vitest";
import { BOOT_INTRO_MAX_HOLD_MS } from "@tentacle-tv/shared/brandIntro";
import { BOOT_LANGUAGE_WAIT_MS, bootLanguageToApply } from "./bootLanguage";

const asked = { answer: "en", asked: "fr", current: "fr", askedToken: "t1", currentToken: "t1" };

describe("la langue au démarrage", () => {
  it("celle du serveur s'applique, à temps ou en retard", () => {
    expect(bootLanguageToApply(asked)).toBe("en");
  });

  it("la même, ou rien de réglé : rien à changer", () => {
    expect(bootLanguageToApply({ ...asked, answer: "fr" })).toBeNull();
    expect(bootLanguageToApply({ ...asked, answer: null })).toBeNull();
  });

  it("une réponse tardive ne touche ni un autre profil, ni une langue choisie entre-temps", () => {
    expect(bootLanguageToApply({ ...asked, currentToken: "t2" })).toBeNull();
    expect(bootLanguageToApply({ ...asked, currentToken: null })).toBeNull();
    expect(bootLanguageToApply({ ...asked, current: "de" })).toBeNull();
  });

  it("l'app est montée bien avant que l'ouverture ne renonce", () => {
    expect(BOOT_LANGUAGE_WAIT_MS).toBeLessThan(BOOT_INTRO_MAX_HOLD_MS / 2);
  });
});

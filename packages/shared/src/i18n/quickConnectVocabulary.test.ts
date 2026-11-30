import { describe, expect, it } from "vitest";
import fr from "./locales/fr/quickConnect";
import en from "./locales/en/quickConnect";
import { QUICK_CONNECT_KINDS, QUICK_CONNECT_REFUSALS } from "../quickConnect/quickConnectContract";

const keys = (value: object, prefix = ""): string[] =>
  Object.entries(value).flatMap(([key, child]) => (typeof child === "string" ? [`${prefix}${key}`] : keys(child as object, `${prefix}${key}.`)));

describe("les mots de la connexion rapide", () => {
  it("le nom est celui de Jellyfin, dans chaque langue", () => {
    expect([fr.title, en.title]).toEqual(["Connexion rapide", "Quick Connect"]);
    expect([fr.codeLabel, en.codeLabel]).toEqual(["Code de connexion rapide", "Quick Connect code"]);
  });

  it("le français et l'anglais ont les mêmes clés", () => {
    expect(keys(en).sort()).toEqual(keys(fr).sort());
  });

  it("chaque refus du contrat et chaque sorte d'appareil a ses mots", () => {
    for (const code of QUICK_CONNECT_REFUSALS) expect(fr.refusals[code], code).toBeTruthy();
    for (const kind of QUICK_CONNECT_KINDS) expect(fr.kinds[kind], kind).toBeTruthy();
  });

  it("on ne « jumelle » plus : le mot d'avant ne revient pas", () => {
    for (const text of [...Object.values(fr.refusals), fr.approveIntro, fr.showCode]) expect(text.toLowerCase()).not.toContain("jumel");
  });
});

import { describe, expect, it } from "vitest";
import type { ViewAction } from "../types";
import { keyOfView, leadsToPage, originOfView, readHref, readState } from "./address";

const open = (tone: ViewAction["tone"], as: "page" | "sheet" = "sheet"): ViewAction => ({
  id: "open", label: "Ouvrir", icon: null, tone, confirm: null, disabled: false, pressed: null, do: { kind: "view", path: "/views/plat", params: { id: "7" }, as },
});

describe("l'adresse d'une vue", () => {
  it("a le même nom quel que soit l'ordre de son état, et sans ses clés vides", () => {
    expect(keyOfView({ pluginId: "x", path: "/v", state: { b: "2", a: "1", c: "" } })).toBe("x|/v|a=1|b=2");
    expect(originOfView({ pluginId: "x", path: "/v", state: {} })).toBe("view:x|/v");
  });
  it("lit la route et l'état d'un lien, et un état abîmé vaut aucun", () => {
    expect(readHref("/recettes?plat=movie:7&vue=mois")).toEqual({ path: "/recettes", state: { plat: "movie:7", vue: "mois" } });
    expect(readHref("/recettes")).toEqual({ path: "/recettes", state: {} });
    expect([readState("{abîmé"), readState(undefined), readState('{"a":"1","b":2}')]).toEqual([{}, {}, { a: "1" }]);
  });
  it("un élément s'ouvre en fiche ; un geste mis en avant garde sa feuille", () => {
    expect(leadsToPage(open("quiet"), null)).toBe(true);
    expect(leadsToPage(open("primary"), null)).toBe(false);
    expect(leadsToPage(open("secondary"), "movie:603")).toBe(true);
  });
});

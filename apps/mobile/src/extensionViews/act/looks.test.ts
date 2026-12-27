import { describe, expect, it } from "vitest";
import { VIEW_ICONS } from "../../../../../packages/shared/src/plugins/views/viewContract";
import { GLYPHS } from "../../kit/icons/glyphs.generated";
import { CONTRACT_ICONS, iconOf } from "./looks";

describe("les icônes du contrat", () => {
  it("chacune a la sienne dans la police du kit, et une inconnue n'en a pas", () => {
    expect([...CONTRACT_ICONS].sort()).toEqual([...VIEW_ICONS].sort());
    expect(CONTRACT_ICONS.filter((name) => !(iconOf(name)! in GLYPHS))).toEqual([]);
    expect([iconOf("constructor"), iconOf("inconnue"), iconOf(null)]).toEqual([undefined, undefined, undefined]);
  });
});

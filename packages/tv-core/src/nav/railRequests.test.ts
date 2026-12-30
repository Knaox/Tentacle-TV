import { describe, expect, it } from "vitest";

import { isPushedPage, isRailPage } from "./railPages";
import { requestRowKey, requestsAfterLeave, requestsDockLocked, requestsEntryKey } from "./railRequests";

describe("« Mes demandes », une page de la barre", () => {
  it("c'est une page du rail : Retour ouvre la barre, elle ne s'empile pas", () => {
    expect(isRailPage("Requests")).toBe(true);
    expect(isPushedPage("Requests", true)).toBe(false);
  });

  it("son entrée est verrouillée pendant un déplacement", () => {
    expect(requestsDockLocked(true)).toBe(true);
    expect(requestsDockLocked(false)).toBe(false);
  });

  it("on entre par la première demande, par la sortie d'une page vide, par rien tant qu'elle se lit", () => {
    expect(requestsEntryKey(["movie:1", "tv:2"])).toBe(requestRowKey("movie:1"));
    expect(requestsEntryKey([])).toBe("empty:primary");
    expect(requestsEntryKey(null)).toBeNull();
  });

  it("la demande focalisée arrive et quitte la liste : la suivante prend le focus, sinon la dernière", () => {
    const before = ["a", "b", "c"];
    expect(requestsAfterLeave({ before, after: ["a", "c"], lastFocusedKey: requestRowKey("b") })).toBe(requestRowKey("c"));
    expect(requestsAfterLeave({ before, after: ["a", "b"], lastFocusedKey: requestRowKey("c") })).toBe(requestRowKey("b"));
    expect(requestsAfterLeave({ before: ["a"], after: [], lastFocusedKey: requestRowKey("a") })).toBe("empty:primary");
  });

  it("rien à réclamer quand elle est encore là, ou quand le focus est ailleurs", () => {
    expect(requestsAfterLeave({ before: ["a", "b"], after: ["a"], lastFocusedKey: requestRowKey("a") })).toBeNull();
    expect(requestsAfterLeave({ before: ["a"], after: [], lastFocusedKey: "nav:Requests" })).toBeNull();
    expect(requestsAfterLeave({ before: ["a"], after: [], lastFocusedKey: null })).toBeNull();
  });
});

import { describe, expect, it } from "vitest";
import { describeProblem } from "@tentacle-tv/shared";
import { cleanMessage, crashProblem } from "./crash";

describe("l'écran de plantage, sans moteur", () => {
  it.each([true, false])("dit les mêmes mots et offre les mêmes gestes que le modèle commun (retour : %s)", (canGoBack) => {
    const { details, ...ours } = crashProblem(new TypeError("undefined is not a function"), canGoBack);
    const { details: _none, ...common } = describeProblem({ cause: "renderCrash", context: "screen", availability: { canGoBack } });
    expect(ours).toEqual(common);
    expect(details).toEqual([{ key: "errors:detailMessage", values: { message: "TypeError: undefined is not a function" } }]);
  });

  it("ne montre ni jeton ni requête", () => {
    const shown = cleanMessage('GET http://a/b?api_key=s1 Authorization: Bearer s2 Token="s3" password=s4');
    for (const secret of ["s1", "s2", "s3", "s4"]) expect(shown).not.toContain(secret);
    expect(shown).toContain("http://a/b");
  });
});

import { describe, expect, it } from "vitest";
import { passwordProblem } from "./passwordRule";

describe("un nouveau mot de passe", () => {
  it("a six caractères au moins, puis le même deux fois", () => {
    expect(passwordProblem("court", "court", 6)).toBe("short");
    expect(passwordProblem("assez long", "assez  long", 6)).toBe("different");
    expect(passwordProblem("assez long", "assez long", 6)).toBeNull();
  });
});

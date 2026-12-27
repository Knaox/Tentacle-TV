import { describe, expect, it } from "vitest";
import { passwordProblem } from "./passwordRule";

describe("un nouveau mot de passe", () => {
  it("a six caractères au moins, puis le même deux fois", () => {
    expect(passwordProblem("court", "court")).toBe("short");
    expect(passwordProblem("assez long", "assez  long")).toBe("different");
    expect(passwordProblem("assez long", "assez long")).toBeNull();
  });
});

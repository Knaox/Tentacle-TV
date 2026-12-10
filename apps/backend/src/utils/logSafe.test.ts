import { describe, expect, it } from "vitest";
import { forLog } from "./logSafe";

describe("forLog", () => {
  it("retire toute fin de ligne : une valeur ne forge pas une seconde entrée de journal", () => {
    expect(forLog("abc\n[auth] admin connecté")).toBe("abc[auth] admin connecté");
    expect(forLog("a\r\nb\u2028c\u2029d")).toBe("abcd");
  });

  it("laisse intacte une valeur ordinaire, et accepte ce qui n'est pas une chaîne", () => {
    expect(forLog("dQw4w9WgXcQ")).toBe("dQw4w9WgXcQ");
    expect(forLog(42)).toBe("42");
    expect(forLog(undefined)).toBe("undefined");
  });
});

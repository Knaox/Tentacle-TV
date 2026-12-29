import { describe, expect, it } from "vitest";
import { say, sayAll } from "./said";

const t = (key: string, values?: Record<string, unknown>) => `${key}${values && Object.keys(values).length > 0 ? JSON.stringify(values) : ""}`;

describe("dire ce que le moteur fait dire", () => {
  it("un texte tel quel, une phrase, et une phrase qui en nomme une autre", () => {
    expect(say("3 h 05", t)).toBe("3 h 05");
    expect(say({ key: "stats:rhythmTitle" }, t)).toBe("stats:rhythmTitle");
    expect(say({ key: "a", values: { weekday: { key: "b" }, hour: 21 } }, t)).toBe('a{"weekday":"b","hour":21}');
  });

  it("à la suite, sans trou", () => {
    expect(sayAll(["un", "", "deux"], t, ", ")).toBe("un, deux");
  });
});

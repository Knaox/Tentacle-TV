import { describe, expect, it } from "vitest";
import { codeSigns, pairOutcomeText } from "./pairOutcome";

const t = (key: string, values?: Record<string, string | number>) => (values ? `${key}(${values.count})` : key);

describe("ce qu'est devenu le code d'une TV", () => {
  it("chaque issue a sa phrase, et la réussite n'en a pas besoin", () => {
    expect(pairOutcomeText({ kind: "paired" }, t)).toBeNull();
    expect(pairOutcomeText({ kind: "badCode" }, t)).toBe("pairing:codeInvalid");
    expect(pairOutcomeText({ kind: "invalidCode" }, t)).toBe("pairing:codeInvalid");
    expect(pairOutcomeText({ kind: "noAddress" }, t)).toBe("pairing:pairingUnavailable");
    expect(pairOutcomeText({ kind: "relayFailed" }, t)).toBe("pairing:relayError");
    expect(pairOutcomeText({ kind: "refused", code: "account_max_sessions", maxSessions: 3 }, t)).toBe("accountAccess:refusals.account_max_sessions(3)");
  });

  it("un code collé se range tout seul", () => {
    expect(codeSigns(" k7-m2 x", 4)).toBe("K7M2");
    expect(codeSigns("é!", 4)).toBe("");
  });
});

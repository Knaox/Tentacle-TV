import { describe, expect, it } from "vitest";
import { homeStripKind } from "./homeStripModel";

const alone = { isInGroup: false, live: false, elsewhere: null, invites: [] };
const elsewhere = { groupId: "g", hostUsername: "Malo", itemId: null, memberCount: 2, deviceCount: 1 };
const pill = { kind: "movie" as const, startedBy: "Malo", sessionId: 1 };

describe("la ligne de l'accueil", () => {
  it("rien quand il n'y a rien", () => {
    expect(homeStripKind(null, null, false)).toBeNull();
    expect(homeStripKind(alone, null, false)).toBeNull();
  });
  it("dans un groupe : l'affinité, puis la lecture, puis le groupe", () => {
    const inGroup = { ...alone, isInGroup: true };
    expect(homeStripKind({ ...inGroup, live: true }, pill, false)).toBe("affinity");
    expect(homeStripKind({ ...inGroup, live: true }, null, false)).toBe("playing");
    expect(homeStripKind(inGroup, null, false)).toBe("group");
  });
  it("hors d'un groupe : les invitations avant l'autre appareil", () => {
    expect(homeStripKind({ ...alone, invites: [{}], elsewhere }, null, false)).toBe("invites");
    expect(homeStripKind({ ...alone, elsewhere }, null, false)).toBe("elsewhere");
    expect(homeStripKind({ ...alone, elsewhere }, null, true)).toBeNull();
  });
});

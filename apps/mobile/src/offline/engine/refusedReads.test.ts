import { describe, expect, it } from "vitest";
import { wasRefusedOffline } from "./refusedReads";

const read = (key: readonly unknown[], status: string) => wasRefusedOffline({ queryKey: key, state: { status } });

describe("ce qui se redemande quand la base des titres gardés s'ouvre", () => {
  it("une lecture du hors ligne refusée, et elle seule", () => {
    expect(read(["core", { domain: "offline", type: "offlineHome" }], "error")).toBe(true);
    expect(read(["core", { domain: "offline", type: "offlineHome" }], "success")).toBe(false);
    expect(read(["core", { domain: "library", type: "home" }], "error")).toBe(false);
    expect(read(["core", null], "error")).toBe(false);
    expect(read(["plugins", "active"], "error")).toBe(false);
  });
});

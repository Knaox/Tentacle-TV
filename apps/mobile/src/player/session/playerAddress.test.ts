import { describe, expect, it } from "vitest";
import { playerHref, readWatchAddress } from "./playerAddress";

describe("l'adresse du lecteur", () => {
  it("un titre seul garde l'adresse d'avant", () => {
    expect(playerHref({ itemId: "abc" })).toBe("/watch/abc");
  });

  it("la version, l'instant et « en ligne » voyagent dans l'adresse", () => {
    expect(playerHref({ itemId: "abc", version: "v&1", startSeconds: 0, fromServer: true }))
      .toBe("/watch/abc?version=v%261&start=0&source=server");
  });

  it("se relit, et un instant illisible vaut la reprise", () => {
    expect(readWatchAddress({ itemId: "abc", version: "v1", start: "12.5", source: "server" }))
      .toEqual({ itemId: "abc", version: "v1", startSeconds: 12.5, fromServer: true });
    expect(readWatchAddress({ itemId: "abc", start: "tout" }).startSeconds).toBeNull();
    expect(readWatchAddress({ itemId: ["abc", "def"], start: "-4" })).toEqual({ itemId: "abc", version: null, startSeconds: null, fromServer: false });
  });
});

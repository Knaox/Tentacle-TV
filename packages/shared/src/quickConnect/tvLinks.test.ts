import { describe, expect, it } from "vitest";
import { parseQuickConnectLink } from "./quickConnectContract";
import { readQuickConnectLink } from "./quickConnectScan";
import { buildPairTvLink, buildQuickConnectAppLink, pairTvCodeOf, readPairTvLink } from "./tvLinks";

describe("le lien d'un code de jumelage", () => {
  it("s'écrit, puis se relit", () => {
    expect(buildPairTvLink("K7M4")).toBe("tentacle://pair-tv?code=K7M4");
    expect(readPairTvLink(buildPairTvLink("K7M4"))).toBe("K7M4");
    expect(readPairTvLink("tentacle://pair-tv/?code=k7m4")).toBe("K7M4");
  });

  it("refuse tout ce qui n'en est pas un", () => {
    for (const link of [
      "tentacle://pair-tv",
      "tentacle://pair-tv?code=",
      "tentacle://pair-tv?code=K7M",
      "tentacle://pair-tv?code=K7M4X",
      "tentacle://pair-tv?code=K7%2",
      "tentacle://pair-tv?autre=K7M4",
      "tentacle://pair-tvs?code=K7M4",
      "https://exemple.fr/pair-tv?code=K7M4",
      "tentacle://quick-connect#v=1&c=482913",
      "",
    ]) expect(readPairTvLink(link), link).toBeNull();
  });

  it("un code : quatre signes, casse et espaces pardonnés", () => {
    expect(pairTvCodeOf(" k7 m4 ")).toBe("K7M4");
    expect(pairTvCodeOf("482913")).toBeNull();
    expect(pairTvCodeOf(undefined)).toBeNull();
  });
});

describe("le lien de la connexion rapide qui ouvre l'app", () => {
  it("porte le schéma de l'app, et ce que lisent le contrat et le mobile", () => {
    const link = buildQuickConnectAppLink({ code: "482913", serverId: "abc 123" });
    expect(link).toBe("tentacle://quick-connect#v=1&c=482913&s=abc%20123");
    expect(parseQuickConnectLink(link)).toEqual({ code: "482913", key: undefined, serverId: "abc 123" });
    expect(readQuickConnectLink(link)).toMatchObject({ code: "482913", serverId: "abc 123", serverUrl: null });
  });

  it("n'est jamais pris pour un lien de jumelage, ni l'inverse", () => {
    expect(readPairTvLink(buildQuickConnectAppLink({ code: "482913" }))).toBeNull();
    expect(readQuickConnectLink(buildPairTvLink("K7M4"))).toBeNull();
  });
});

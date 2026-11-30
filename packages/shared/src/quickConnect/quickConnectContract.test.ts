import { describe, expect, it } from "vitest";
import {
  QUICK_CONNECT_RELAY_ALPHABET as ALPHABET,
  buildQuickConnectLink,
  parseQuickConnectCode,
  parseQuickConnectLink,
  quickConnectGrantOf,
  quickConnectRelayCheckChar,
} from "./quickConnectContract";

const relayCode = (body: string) => body + quickConnectRelayCheckChar(body);

describe("les codes de la connexion rapide", () => {
  it("six chiffres : un code du serveur, espaces pardonnés", () => {
    expect(parseQuickConnectCode("482 913")).toEqual({ via: "server", code: "482913" });
    expect(parseQuickConnectCode("48291")).toBeNull();
    expect(parseQuickConnectCode("4829133")).toBeNull();
  });

  it("huit caractères à clé de contrôle : un code du relais, tiret et casse pardonnés", () => {
    const code = relayCode("K7QF2M9");
    expect(parseQuickConnectCode(`${code.slice(0, 4)}-${code.slice(4)}`.toLowerCase())).toEqual({ via: "relay", code });
    expect(parseQuickConnectCode("K7QF2M9")).toBeNull();
  });

  it("toute faute d'UN signe est refusée", () => {
    const code = relayCode("ABCDEFG");
    for (let index = 0; index < code.length; index += 1) {
      for (const sign of ALPHABET) {
        if (sign === code[index]) continue;
        expect(parseQuickConnectCode(code.slice(0, index) + sign + code.slice(index + 1))).toBeNull();
      }
    }
  });

  it("toute inversion de deux signes voisins est refusée", () => {
    const code = relayCode("Q2W3E4R");
    for (let index = 0; index < code.length - 1; index += 1) {
      if (code[index] === code[index + 1]) continue;
      const swapped = code.slice(0, index) + code[index + 1] + code[index] + code.slice(index + 2);
      expect(parseQuickConnectCode(swapped)).toBeNull();
    }
  });

  it("un signe hors alphabet n'a pas de clé de contrôle", () => {
    expect(quickConnectRelayCheckChar("ABCDEF0")).toBe("");
    expect(quickConnectRelayCheckChar("ABC")).toBe("");
  });

  it("une TV reçoit une session d'appareil, les autres une session de compte", () => {
    expect(quickConnectGrantOf("tv")).toBe("device");
    expect(["mobile", "desktop", "web"].map((kind) => quickConnectGrantOf(kind as "mobile"))).toEqual(["account", "account", "account"]);
  });
});

describe("le lien du QR code", () => {
  const key = "A".repeat(43);

  it("tout est après le # et se relit", () => {
    const link = buildQuickConnectLink({ code: "482913", key, serverId: "abc123" });
    expect(link.startsWith("https://tentacletv.app/c#")).toBe(true);
    expect(link.split("#")[0]).not.toContain("482913");
    expect(parseQuickConnectLink(link)).toEqual({ code: "482913", key, serverId: "abc123" });
  });

  it("le schéma de l'app se lit aussi ; un autre lien, non", () => {
    expect(parseQuickConnectLink(`tentacle://quick-connect#v=1&c=482913`)).toEqual({ code: "482913", key: undefined, serverId: undefined });
    expect(parseQuickConnectLink("https://exemple.test/c#v=1&c=482913")).toBeNull();
    expect(parseQuickConnectLink("https://tentacletv.app/c#v=2&c=482913")).toBeNull();
    expect(parseQuickConnectLink("https://tentacletv.app/c#v=1&c=48291")).toBeNull();
    expect(parseQuickConnectLink("https://tentacletv.app/c")).toBeNull();
  });
});

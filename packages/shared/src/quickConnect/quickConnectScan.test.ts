import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { parseQuickConnectCode } from "./quickConnectContract";
import { quickConnectTargetOfScan, quickConnectTargetOfTyped, readQuickConnectLink } from "./quickConnectScan";

/** La connexion rapide côté qui VALIDE (S1205) : la lecture du QR du bureau, tenue égale au moteur. */

interface ParityCase {
  name: string;
  input: { link?: string; typed?: string };
  expected: { link?: unknown; code?: unknown };
}

const here = dirname(fileURLToPath(import.meta.url));
const cases = (JSON.parse(readFileSync(resolve(here, "../../../../core/parity/session/rapid_codes.cases.json"), "utf8")) as { cases: ParityCase[] }).cases;

describe("les cas communs du moteur (rapid_codes.cases.json)", () => {
  const links = cases.filter((c) => c.input.link !== undefined);
  const typed = cases.filter((c) => c.input.typed !== undefined);

  it("il y en a de chaque sorte", () => {
    expect(links.length).toBeGreaterThan(10);
    expect(typed.length).toBeGreaterThan(5);
  });

  for (const c of links) {
    it(c.name, () => {
      expect(readQuickConnectLink(c.input.link as string)).toEqual(c.expected.link);
    });
  }

  for (const c of typed) {
    it(c.name, () => {
      expect(parseQuickConnectCode(c.input.typed as string)).toEqual(c.expected.code ?? null);
    });
  }
});

describe("ce que l'écran demande au serveur", () => {
  const key = "AbCdEfGhIjKlMnOpQrStUvWxYz0123456789-_AbCdE";

  it("le lien du QR du bureau (≈ 110 signes, à l'adresse de son serveur) : code, clé, serveur", () => {
    const text = `https://tentacle.exemple.test/c#v=1&c=482913&k=${key}&s=0123456789abcdef0123456789abcdef`;
    expect(quickConnectTargetOfScan(text)).toEqual({ code: { via: "server", code: "482913" }, key, serverUrl: "https://tentacle.exemple.test", fromQr: true });
  });

  it("un code de relais au schéma de l'app", () => {
    expect(quickConnectTargetOfScan("tentacle://quick-connect#v=1&c=K7QF2M9H")?.code).toEqual({ via: "relay", code: "K7QF2M9H" });
  });

  it("un QR qui ne porte que le code", () => {
    expect(quickConnectTargetOfScan(" 482 913 ")?.code.code).toBe("482913");
  });

  it("un QR qui n'est pas une connexion rapide (une page, un autre lien) : rien", () => {
    expect(quickConnectTargetOfScan("https://exemple.test/autre#v=1&c=482913")).toBeNull();
    expect(quickConnectTargetOfScan("WIFI:S:maison;T:WPA;P:secret;;")).toBeNull();
  });

  it("un code tapé : forme pardonnée, clé de contrôle tenue, sans clé ni serveur", () => {
    expect(quickConnectTargetOfTyped("482-913")).toEqual({ code: { via: "server", code: "482913" }, key: null, serverUrl: null, fromQr: false });
    expect(quickConnectTargetOfTyped("48291")).toBeNull();
    expect(quickConnectTargetOfTyped("K7QF2M9A")).toBeNull();
  });
});

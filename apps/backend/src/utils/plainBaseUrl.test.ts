import { describe, expect, it } from "vitest";
import { PLAIN_BASE_URL } from "./plainBaseUrl";

describe("adresse de base saisie par l'administration", () => {
  it("accepte une base http(s) : nom, IPv4, IPv6, port, sous-chemin, barre finale", () => {
    for (const url of [
      "http://jellyfin:8096",
      "https://media.example.com",
      "HTTP://192.168.1.20:8096/",
      "http://[fd00::12]:8096",
      "https://example.com/jellyfin",
      "https://example.com/mon%20dossier/",
    ]) {
      expect(PLAIN_BASE_URL.test(url), url).toBe(true);
    }
  });

  it("refuse identifiants, requête, fragment, espace et autre protocole", () => {
    for (const url of [
      "http://admin:secret@jellyfin:8096",
      "http://jellyfin:8096?x=1",
      "http://jellyfin:8096/#frag",
      "http://jelly fin:8096",
      "file:///etc/passwd",
      "ftp://example.com",
      "//example.com",
      "http://example.com\\@evil.test",
    ]) {
      expect(PLAIN_BASE_URL.test(url), url).toBe(false);
    }
  });

  it("répond en temps linéaire sur une longue suite de barres", () => {
    const started = performance.now();
    PLAIN_BASE_URL.test(`http://a${"/".repeat(50_000)}?`);
    expect(performance.now() - started).toBeLessThan(200);
  });
});

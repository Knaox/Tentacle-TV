import { describe, expect, it } from "vitest";
import { generateDeviceKeyPair, openSealed, readDeviceKey, sealFor } from "./sealing";

describe("le pli scellé de la connexion rapide", () => {
  it("seul l'appareil qui a donné la clé l'ouvre", () => {
    const device = generateDeviceKeyPair();
    const other = generateDeviceKeyPair();
    const sealed = sealFor(device.publicKey, Buffer.from('{"session":"account"}', "utf8"))!;
    expect(openSealed(device.privateKey, sealed)?.toString("utf8")).toBe('{"session":"account"}');
    expect(openSealed(other.privateKey, sealed)).toBeNull();
  });

  it("chaque pli a sa clé éphémère et son nonce ; le texte n'y paraît pas", () => {
    const device = generateDeviceKeyPair();
    const first = sealFor(device.publicKey, Buffer.from("jeton-tres-secret"))!;
    const second = sealFor(device.publicKey, Buffer.from("jeton-tres-secret"))!;
    expect(first.epk).not.toBe(second.epk);
    expect(first.ciphertext).not.toBe(second.ciphertext);
    expect(Buffer.from(first.ciphertext, "base64url").toString("latin1")).not.toContain("jeton");
    expect(Buffer.from(first.nonce, "base64url")).toHaveLength(12);
  });

  it("un pli altéré ne s'ouvre pas", () => {
    const device = generateDeviceKeyPair();
    const sealed = sealFor(device.publicKey, Buffer.from("contenu"))!;
    const body = Buffer.from(sealed.ciphertext, "base64url");
    body[0] ^= 1;
    expect(openSealed(device.privateKey, { ...sealed, ciphertext: body.toString("base64url") })).toBeNull();
  });

  it("refuse ce qui n'est pas une clé : mauvaise forme, point que X25519 rejette", () => {
    expect(readDeviceKey("trop-court")).toBeNull();
    expect(sealFor("trop-court", Buffer.from("x"))).toBeNull();
    // Le point nul : 32 octets, mais l'échange donne zéro — Node le refuse.
    expect(sealFor(Buffer.alloc(32).toString("base64url"), Buffer.from("x"))).toBeNull();
  });
});

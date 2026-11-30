import crypto from "crypto";
import { QUICK_CONNECT_SEAL_INFO, type QuickConnectSealed } from "./quickConnectContract";

/**
 * Le PLI SCELLÉ de la connexion rapide : la session n'est lisible que par
 * l'appareil qui a donné sa clé publique à la demande (et l'a dessinée dans
 * son QR code). Un curieux sur le réseau, un relais ou un faux serveur placés
 * au milieu n'y lisent rien.
 *
 * X25519 (clé éphémère du serveur × clé de l'appareil) → HKDF-SHA256 (sel :
 * les deux clés publiques, étiquette `QUICK_CONNECT_SEAL_INFO`) →
 * ChaCha20-Poly1305 (nonce de 12 octets, étiquette de 16 octets à la suite du
 * chiffré). Rien que le module `crypto` de Node ; le moteur ouvre le pli avec
 * les mêmes briques.
 */

/** L'enveloppe ASN.1 d'une clé publique X25519 brute (32 octets). */
const X25519_SPKI_PREFIX = Buffer.from("302a300506032b656e032100", "hex");
const X25519_PKCS8_PREFIX = Buffer.from("302e020100300506032b656e04220420", "hex");

function publicKeyFromRaw(raw: Buffer): crypto.KeyObject {
  return crypto.createPublicKey({ key: Buffer.concat([X25519_SPKI_PREFIX, raw]), format: "der", type: "spki" });
}

function rawPublicKey(key: crypto.KeyObject): Buffer {
  return Buffer.from(key.export({ format: "der", type: "spki" })).subarray(-32);
}

function sealingKey(shared: Buffer, ephemeral: Buffer, recipient: Buffer): Buffer {
  return Buffer.from(crypto.hkdfSync("sha256", shared, Buffer.concat([ephemeral, recipient]), QUICK_CONNECT_SEAL_INFO, 32));
}

/** La clé publique donnée par un appareil : 32 octets en base64url, ou rien. */
export function readDeviceKey(key: string): Buffer | null {
  if (!/^[A-Za-z0-9_-]{43}$/.test(key)) return null;
  const raw = Buffer.from(key, "base64url");
  return raw.length === 32 ? raw : null;
}

/** Scelle `plaintext` pour la clé de l'appareil ; `null` si la clé n'en est pas une. */
export function sealFor(deviceKey: string, plaintext: Buffer): QuickConnectSealed | null {
  const recipient = readDeviceKey(deviceKey);
  if (!recipient) return null;
  try {
    const ephemeral = crypto.generateKeyPairSync("x25519");
    const epk = rawPublicKey(ephemeral.publicKey);
    const shared = crypto.diffieHellman({ privateKey: ephemeral.privateKey, publicKey: publicKeyFromRaw(recipient) });
    const nonce = crypto.randomBytes(12);
    const cipher = crypto.createCipheriv("chacha20-poly1305", sealingKey(shared, epk, recipient), nonce, { authTagLength: 16 });
    const ciphertext = Buffer.concat([cipher.update(plaintext), cipher.final(), cipher.getAuthTag()]);
    return { epk: epk.toString("base64url"), nonce: nonce.toString("base64url"), ciphertext: ciphertext.toString("base64url") };
  } catch {
    // Une clé de 32 octets que X25519 refuse (point d'ordre faible) : pas de pli.
    return null;
  }
}

/** Une paire de clés d'appareil — pour les essais et les bancs (le moteur a la sienne). */
export function generateDeviceKeyPair(): { publicKey: string; privateKey: Buffer } {
  const pair = crypto.generateKeyPairSync("x25519");
  return {
    publicKey: rawPublicKey(pair.publicKey).toString("base64url"),
    privateKey: Buffer.from(pair.privateKey.export({ format: "der", type: "pkcs8" })).subarray(-32),
  };
}

/** Ouvre un pli avec la clé privée brute de l'appareil ; `null` s'il n'est pas pour elle. */
export function openSealed(privateKey: Buffer, sealed: QuickConnectSealed): Buffer | null {
  try {
    const own = crypto.createPrivateKey({ key: Buffer.concat([X25519_PKCS8_PREFIX, privateKey]), format: "der", type: "pkcs8" });
    const epk = Buffer.from(sealed.epk, "base64url");
    const shared = crypto.diffieHellman({ privateKey: own, publicKey: publicKeyFromRaw(epk) });
    const recipient = rawPublicKey(crypto.createPublicKey(own));
    const body = Buffer.from(sealed.ciphertext, "base64url");
    const decipher = crypto.createDecipheriv("chacha20-poly1305", sealingKey(shared, epk, recipient), Buffer.from(sealed.nonce, "base64url"), {
      authTagLength: 16,
    });
    decipher.setAuthTag(body.subarray(-16));
    return Buffer.concat([decipher.update(body.subarray(0, -16)), decipher.final()]);
  } catch {
    return null;
  }
}

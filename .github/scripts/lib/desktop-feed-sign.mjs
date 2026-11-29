// L'ENVELOPPE signée du flux de mise à jour du bureau Rust — celle que l'app ouvre
// (`apps/desktop/crates/tentacle-updater/src/envelope.rs`) :
//
//   { "format": 1, "keyId": "…", "manifest": "<texte JSON>", "signature": "<base64>" }
//
// La signature ed25519 porte sur les OCTETS UTF-8 du champ `manifest`, tels quels. La clé
// privée (PEM PKCS#8) est un SECRET de la CI, jamais dans le dépôt ; la clé publique se
// compile dans l'app (`TENTACLE_UPDATE_PUBLIC_KEYS=id:base64`). `node:crypto` seulement.
import { createPrivateKey, createPublicKey, sign, verify } from 'node:crypto';

/** La clé publique (32 octets, base64) d'une clé privée PEM : ce qui se compile dans l'app. */
export function publicKeyOf(privatePem) {
  const jwk = createPublicKey(createPrivateKey(privatePem)).export({ format: 'jwk' });
  return Buffer.from(jwk.x, 'base64url').toString('base64');
}

/** Signe un manifeste ; rend le TEXTE de l'enveloppe (ce qui se publie). */
export function signEnvelope(manifest, privatePem, keyId) {
  const text = JSON.stringify(manifest, null, 2);
  const signature = sign(null, Buffer.from(text, 'utf8'), createPrivateKey(privatePem)).toString('base64');
  return `${JSON.stringify({ format: 1, keyId, manifest: text, signature }, null, 2)}\n`;
}

/**
 * Ouvre une enveloppe avec des clés de confiance `{ id: base64 }` — le pendant JavaScript
 * de l'app, pour les essais et le geste « flux seul » (relire le flux en service). Le
 * contrôle AVANT PUBLICATION, lui, passe par le binaire de l'app (`tentacle-update-verify`).
 */
export function openEnvelope(envelopeText, keys) {
  let envelope;
  try {
    envelope = JSON.parse(envelopeText);
  } catch {
    return { ok: false, code: 'envelope_unreadable' };
  }
  if (!envelope || typeof envelope !== 'object' || envelope.format !== 1) return { ok: false, code: 'envelope_format' };
  const { keyId, manifest, signature } = envelope;
  if (typeof manifest !== 'string' || !manifest || typeof signature !== 'string') return { ok: false, code: 'envelope_incomplete' };
  const key = Object.hasOwn(keys ?? {}, keyId) ? keys[keyId] : null;
  if (!key) return { ok: false, code: 'unknown_key' };
  const publicKey = createPublicKey({ key: { kty: 'OKP', crv: 'Ed25519', x: Buffer.from(key, 'base64').toString('base64url') }, format: 'jwk' });
  if (!verify(null, Buffer.from(manifest, 'utf8'), publicKey, Buffer.from(signature, 'base64'))) {
    return { ok: false, code: 'bad_signature' };
  }
  try {
    return { ok: true, keyId, manifest: JSON.parse(manifest) };
  } catch {
    return { ok: false, code: 'manifest_unreadable' };
  }
}

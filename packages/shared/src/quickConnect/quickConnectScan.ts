/**
 * LA CONNEXION RAPIDE — ce que lit l'appareil qui VALIDE (mobile, S1205) : le texte d'un QR code, ou un code tapé.
 *
 * Le bureau écrit son lien à l'adresse de SON serveur (`<serveur>/c#v=1&c=…[&k=…][&s=…]`, décision I-14 du moteur :
 * `core/…/session/rapid/codes.rs` › `build_link`), ou au schéma de l'app sans serveur connu. `parseQuickConnectLink`
 * du contrat (miroité au backend, intouchable ici) ne lit que le site et le schéma : cette lecture-ci est celle du
 * moteur (`parse_link`), tenue égale par les cas communs `core/parity/session/rapid_codes.cases.json`.
 *
 * Rien de secret dans le lien : le code désigne la demande, la clé (`k`) la vérifie ; ni l'un ni l'autre ne part dans
 * une adresse (`/lookup` les reçoit dans son corps).
 */

import { parseQuickConnectCode, type QuickConnectCode } from "./quickConnectContract";

/** Ce qu'un QR code de connexion rapide dit. */
export interface ScannedQuickConnectLink {
  code: string;
  key: string | null;
  serverId: string | null;
  /** L'adresse du serveur qui a donné le code (`http(s)://…`, sans `/c`) ; `null` pour le schéma ou l'ancien site. */
  serverUrl: string | null;
}

const LEGACY_LINK_BASE = "https://tentacletv.app/c";
const APP_LINK_BASE = "tentacle://quick-connect";
const LINK_PATH = "/c";

/** Une adresse de serveur qu'un lien peut porter : `http(s)://` puis un hôte, sans requête, fragment ni espace. */
function serverOrigin(url: string): boolean {
  const rest = url.startsWith("https://") ? url.slice(8) : url.startsWith("http://") ? url.slice(7) : "";
  const host = rest.split("/")[0] ?? "";
  return host !== "" && !/[?#]/.test(url) && !/\s/.test(url);
}

function decode(value: string): string | null {
  try {
    return decodeURIComponent(value);
  } catch {
    return null;
  }
}

/** Lit un lien de QR (celui d'un serveur, de l'app, ou l'ancien du site) ; `null` s'il n'en est pas un. */
export function readQuickConnectLink(url: string): ScannedQuickConnectLink | null {
  const hash = url.indexOf("#");
  if (hash < 0) return null;
  const rawBase = url.slice(0, hash);
  const base = rawBase.endsWith("/") ? rawBase.slice(0, -1) : rawBase;
  let serverUrl: string | null = null;
  if (base !== APP_LINK_BASE && base !== LEGACY_LINK_BASE) {
    if (!base.endsWith(LINK_PATH)) return null;
    const server = base.slice(0, -LINK_PATH.length);
    if (!serverOrigin(server)) return null;
    serverUrl = server;
  }
  const fields = new Map<string, string>();
  for (const pair of url.slice(hash + 1).split("&")) {
    const equals = pair.indexOf("=");
    if (equals <= 0) continue;
    const value = decode(pair.slice(equals + 1));
    if (value === null) return null;
    fields.set(pair.slice(0, equals), value);
  }
  const code = fields.get("c");
  if (!code || fields.get("v") !== "1" || !parseQuickConnectCode(code)) return null;
  return { code, key: fields.get("k") || null, serverId: fields.get("s") || null, serverUrl };
}

/** Ce qu'on demande au serveur : le code (normalisé) et, s'il vient d'un QR, la clé lue sur l'écran. */
export interface QuickConnectTarget {
  code: QuickConnectCode;
  key: string | null;
  /** Le serveur que nomme le QR, s'il en nomme un (pour dire « autre serveur » quand le code y est inconnu). */
  serverUrl: string | null;
  fromQr: boolean;
}

/** Le texte d'un QR code : un lien de connexion rapide, ou un code seul ; `null` sinon. */
export function quickConnectTargetOfScan(text: string): QuickConnectTarget | null {
  const link = readQuickConnectLink(text.trim());
  if (link) {
    const code = parseQuickConnectCode(link.code);
    return code ? { code, key: link.key, serverUrl: link.serverUrl, fromQr: true } : null;
  }
  const code = parseQuickConnectCode(text);
  return code ? { code, key: null, serverUrl: null, fromQr: true } : null;
}

/** Un code tapé à la main (espaces, tirets et casse pardonnés) ; `null` s'il n'a pas la forme d'un code. */
export function quickConnectTargetOfTyped(text: string): QuickConnectTarget | null {
  const code = parseQuickConnectCode(text);
  return code ? { code, key: null, serverUrl: null, fromQr: false } : null;
}

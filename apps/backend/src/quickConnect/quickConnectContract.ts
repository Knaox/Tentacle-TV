/**
 * LA CONNEXION RAPIDE vers un serveur Tentacle — le CONTRAT (capacité
 * `account.quickConnect`). Le geste du Quick Connect de Jellyfin, pour tout
 * appareil : le nouvel appareil affiche un code, un appareil déjà connecté le
 * valide ; une TV reçoit sa session d'appareil, un téléphone ou un ordinateur
 * une session de COMPTE (celle d'un mot de passe).
 *
 * Trois règles tenues par ce contrat :
 * 1. le CODE désigne la demande, un SECRET la retire. Le secret est tiré par
 *    l'appareil, qui n'en donne que l'empreinte (`verifier`, SHA-256 en
 *    base64url) à la demande, et le secret lui-même une fois, dans le CORPS de
 *    `/claim` ;
 * 2. rien de secret dans une adresse : tout est `POST`, corps JSON ;
 * 3. seule une session PERSONNELLE valide un code.
 *
 * ⚠️ Chemins, champs, sortes et codes de refus traversent le réseau : ils ne
 * se renomment jamais ; on n'y ajoute que du facultatif.
 *
 * MIROIR : `apps/backend/src/quickConnect/quickConnectContract.ts`, octet pour
 * octet (le backend ne dépend pas de `@tentacle-tv/shared`) :
 *
 *   cp packages/shared/src/quickConnect/quickConnectContract.ts apps/backend/src/quickConnect/
 */

export const QUICK_CONNECT_PATHS = {
  initiate: "/api/quick-connect/initiate",
  claim: "/api/quick-connect/claim",
  lookup: "/api/quick-connect/lookup",
  approve: "/api/quick-connect/approve",
  deny: "/api/quick-connect/deny",
  sessions: "/api/quick-connect/sessions",
} as const;

/** La sorte du nouvel appareil : elle décide de ce qui lui est remis. */
export const QUICK_CONNECT_KINDS = ["tv", "mobile", "desktop", "web"] as const;
export type QuickConnectKind = (typeof QUICK_CONNECT_KINDS)[number];

/** `device` : la session d'appareil d'une TV jumelée ; `account` : la session du compte. */
export type QuickConnectGrant = "device" | "account";

export function quickConnectGrantOf(kind: QuickConnectKind): QuickConnectGrant {
  return kind === "tv" ? "device" : "account";
}

/** Durées, en secondes : valider, puis retirer ; le rythme du relevé. */
export const QUICK_CONNECT_CODE_TTL_S = 300;
export const QUICK_CONNECT_CLAIM_WINDOW_S = 120;
export const QUICK_CONNECT_POLL_INTERVAL_S = 2;

/** Le code du SERVEUR : six chiffres (la forme de Jellyfin). */
export const QUICK_CONNECT_SERVER_CODE_LENGTH = 6;
/** Le code du RELAIS : huit caractères, le dernier est une clé de contrôle. */
export const QUICK_CONNECT_RELAY_CODE_LENGTH = 8;
/** 31 signes, sans 0, O, 1, I, L (l'alphabet du jumelage d'avant). */
export const QUICK_CONNECT_RELAY_ALPHABET = "ABCDEFGHJKMNPQRSTUVWXYZ23456789";

/**
 * La clé de contrôle d'un code de relais : somme pondérée (poids 2 à 8) des
 * sept premiers signes, modulo 31. 31 est premier et les poids diffèrent :
 * toute faute d'UN signe et toute inversion de deux voisins sont refusées.
 * Rend "" si le corps n'a pas la forme attendue.
 */
export function quickConnectRelayCheckChar(body: string): string {
  if (body.length !== QUICK_CONNECT_RELAY_CODE_LENGTH - 1) return "";
  let sum = 0;
  for (let index = 0; index < body.length; index += 1) {
    const value = QUICK_CONNECT_RELAY_ALPHABET.indexOf(body[index]);
    if (value < 0) return "";
    sum += (index + 2) * value;
  }
  return QUICK_CONNECT_RELAY_ALPHABET[sum % QUICK_CONNECT_RELAY_ALPHABET.length];
}

export type QuickConnectCode = { via: "server" | "relay"; code: string };

/**
 * Ce que l'utilisateur a tapé (espaces, tirets et casse pardonnés) : un code
 * du serveur, un code du relais dont la clé de contrôle tient, ou rien.
 */
export function parseQuickConnectCode(input: string): QuickConnectCode | null {
  const tidy = input.replace(/[\s-]/g, "").toUpperCase();
  if (/^[0-9]+$/.test(tidy)) {
    return tidy.length === QUICK_CONNECT_SERVER_CODE_LENGTH ? { via: "server", code: tidy } : null;
  }
  if (tidy.length !== QUICK_CONNECT_RELAY_CODE_LENGTH) return null;
  const check = quickConnectRelayCheckChar(tidy.slice(0, -1));
  return check !== "" && check === tidy[tidy.length - 1] ? { via: "relay", code: tidy } : null;
}

/** Les refus, liste FERMÉE (mots : espace i18n `quickConnect`, `refusals.<code>`). */
export const QUICK_CONNECT_REFUSALS = [
  "disabled",
  "invalid_request",
  "too_many_requests",
  "unknown_code",
  "expired",
  "already_approved",
  "personal_session_required",
  "demo_account",
  "account_sessions_unavailable",
  "key_mismatch",
  "no_address",
  "relay_unavailable",
  "jellyfin_unreachable",
] as const;
export type QuickConnectRefusalCode = (typeof QUICK_CONNECT_REFUSALS)[number];

export interface QuickConnectRefusalBody {
  error: QuickConnectRefusalCode;
}

/** `POST /initiate` — sans session. */
export interface QuickConnectInitiateRequest {
  kind: QuickConnectKind;
  /** Le nom montré à qui valide (« Apple TV du salon »). */
  deviceName: string;
  /** L'identité que l'appareil présentera ensuite à Jellyfin. */
  client?: string;
  deviceId?: string;
  version?: string;
  /** base64url(SHA-256(secret)) — 43 caractères. */
  verifier: string;
  /** La clé publique X25519 de l'appareil (base64url, 43 caractères) : la session lui est scellée. */
  key?: string;
}

export interface QuickConnectInitiateReply {
  code: string;
  expiresIn: number;
  interval: number;
  serverId: string;
  serverName: string;
}

/** La session d'une TV : ce que `GET /api/pair/device/status/:code` rendait. */
export interface QuickConnectDeviceSession {
  session: "device";
  token: string;
  user: { id: string; name: string };
}

/** La session d'un compte : la forme de `POST /api/auth/login`. */
export interface QuickConnectAccountSession {
  session: "account";
  AccessToken: string;
  User: unknown;
  ServerId?: string;
  DeviceId: string;
}

/** Ce que le serveur se reconnaît — l'appareil n'emploie sa session qu'à l'une de ces adresses. */
export interface QuickConnectServerProof {
  serverId: string;
  /** L'adresse par laquelle la demande de retrait est arrivée, telle que le serveur l'a vue. */
  reachedAt: string | null;
  addresses: string[];
}

export type QuickConnectDelivered = (QuickConnectDeviceSession | QuickConnectAccountSession) & { server: QuickConnectServerProof };

/** Le pli scellé pour la clé de l'appareil : X25519 + HKDF-SHA256 + ChaCha20-Poly1305, tout en base64url. */
export interface QuickConnectSealed {
  epk: string;
  nonce: string;
  ciphertext: string;
}

/** L'étiquette de dérivation de la clé du pli (HKDF `info`). */
export const QUICK_CONNECT_SEAL_INFO = "tentacle-quick-connect-v1";

/** `POST /claim { secret }` — sans session ; `approved` n'est rendu qu'UNE fois. */
export type QuickConnectClaimReply =
  | { status: "pending"; interval: number }
  | { status: "denied" }
  | { status: "expired" }
  | { status: "approved"; delivered: QuickConnectDelivered }
  | { status: "approved"; sealed: QuickConnectSealed };

/** `POST /lookup { code, key? }` — session personnelle : ce qu'on s'apprête à valider. */
export interface QuickConnectLookupReply {
  requestId: string;
  kind: QuickConnectKind;
  deviceName: string;
  grants: QuickConnectGrant;
  /** Constaté par le serveur (ou le relais), jamais déclaré par l'appareil. */
  origin: "local" | "remote";
  via: "server" | "relay";
  /** La clé lue sur l'écran (QR code) est celle de la demande. */
  keyVerified: boolean;
  /** Le compte qui valide est administrateur : sa session le sera aussi. */
  administrator: boolean;
}

/** `POST /approve { requestId }` · `POST /deny { requestId }`. */
export interface QuickConnectApproveReply {
  approved: true;
  deviceName: string;
}

/** `GET /sessions` : les sessions de COMPTE ouvertes par code (jamais un jeton). */
export interface QuickConnectSessionDto {
  id: string;
  deviceName: string;
  kind: QuickConnectKind;
  origin: "local" | "remote";
  username: string;
  createdAt: string;
}

/** `GET /api/config` → `features.quickConnect` : ce que l'administration laisse allumé. */
export interface QuickConnectFeatures {
  enabled: boolean;
  /** Les sessions de compte par code (faux aussi quand Quick Connect est coupé sur Jellyfin). */
  account: boolean;
  relay: boolean;
}

/** Le lien du QR code : tout est après le `#`, rien n'arrive au site. */
export const QUICK_CONNECT_LINK_BASE = "https://tentacletv.app/c";

export interface QuickConnectLink {
  code: string;
  key?: string;
  serverId?: string;
}

export function buildQuickConnectLink(link: QuickConnectLink): string {
  const parts = ["v=1", `c=${encodeURIComponent(link.code)}`];
  if (link.key) parts.push(`k=${encodeURIComponent(link.key)}`);
  if (link.serverId) parts.push(`s=${encodeURIComponent(link.serverId)}`);
  return `${QUICK_CONNECT_LINK_BASE}#${parts.join("&")}`;
}

/** Lit un lien de QR (le lien du site ou `tentacle://quick-connect#…`) ; rien s'il n'en est pas un. */
export function parseQuickConnectLink(url: string): QuickConnectLink | null {
  const hash = url.indexOf("#");
  if (hash < 0) return null;
  const base = url.slice(0, hash).replace(/\/$/, "");
  if (base !== QUICK_CONNECT_LINK_BASE && base !== "tentacle://quick-connect") return null;
  const fields = new Map<string, string>();
  for (const pair of url.slice(hash + 1).split("&")) {
    const equals = pair.indexOf("=");
    if (equals <= 0) continue;
    try {
      fields.set(pair.slice(0, equals), decodeURIComponent(pair.slice(equals + 1)));
    } catch {
      return null;
    }
  }
  const code = fields.get("c");
  if (fields.get("v") !== "1" || !code || !parseQuickConnectCode(code)) return null;
  return { code, key: fields.get("k") || undefined, serverId: fields.get("s") || undefined };
}

/**
 * LA CONNEXION RAPIDE, l'autre sens — « le téléphone scanne l'ordinateur » (capacité
 * `account.quickConnectInvite`) : un appareil DÉJÀ CONNECTÉ montre un code et son QR code, le nouvel
 * appareil les lit, l'appareil connecté confirme. C'est le complément de `quickConnectContract.ts`,
 * dont il reprend tout ce qui suit la confirmation (`/approve`, `/deny`, `/claim`, le pli scellé).
 *
 * 1. `POST /invite` (session PERSONNELLE) → un code à six chiffres, un témoin, les adresses du serveur ;
 * 2. `POST /join` (le téléphone, sans session) : le code DÉSIGNE l'invitation et ne sert qu'UNE fois ; le
 *    téléphone dépose ce que dépose toute demande : l'empreinte de son secret, sa clé publique ;
 * 3. `POST /invite/status` : l'appareil connecté apprend QUI demande, puis `/approve` ou `/deny` ;
 * 4. `POST /claim` : le téléphone retire sa session avec son secret, scellée pour sa clé.
 *
 * Les trois règles du contrat tiennent : le code désigne, un secret tiré par le TÉLÉPHONE retire ; tout est
 * `POST`, corps JSON ; seule une session personnelle invite et confirme. Lire le QR code ne suffit donc
 * jamais à se connecter : sans la confirmation, rien n'est remis.
 *
 * LE TÉMOIN (`pass`) n'est que dans le QR code. Le téléphone en tire une PREUVE liée à sa clé
 * (`quickConnectJoinProofMessage`) : le serveur sait que la clé reçue est celle du téléphone qui a visé
 * l'écran, et pas celle qu'un intrus aurait glissée en chemin (`keyVerified`). Un code tapé n'a pas de preuve.
 *
 * ⚠️ Chemins, champs et codes traversent le réseau : ils ne se renomment jamais ; on n'y ajoute que du facultatif.
 *
 * MIROIR : `apps/backend/src/quickConnect/quickConnectInvite.ts`, octet pour octet :
 *
 *   cp packages/shared/src/quickConnect/quickConnectInvite.ts apps/backend/src/quickConnect/
 */

import type { QuickConnectInitiateRequest, QuickConnectLookupReply, QuickConnectRefusalCode } from "./quickConnectContract";

export const QUICK_CONNECT_INVITE_PATHS = {
  invite: "/api/quick-connect/invite",
  status: "/api/quick-connect/invite/status",
  cancel: "/api/quick-connect/invite/cancel",
  join: "/api/quick-connect/join",
} as const;

/** Durées, en secondes : lire le code, puis confirmer sur l'appareil connecté. */
export const QUICK_CONNECT_INVITE_TTL_S = 180;
export const QUICK_CONNECT_INVITE_ANSWER_S = 120;

/** `POST /invite` — session personnelle, sans corps. */
export interface QuickConnectInviteReply {
  /** Désigne l'invitation pour l'appareil connecté ; jamais montré. */
  inviteId: string;
  /** Six chiffres, à usage unique. */
  code: string;
  /** Le témoin du QR code (base64url de 16 octets) : jamais affiché en clair, jamais tapé. */
  pass: string;
  expiresIn: number;
  interval: number;
  serverId: string;
  serverName: string;
  /** Les adresses de ce serveur qu'un téléphone peut joindre, la publique d'abord ; vide : aucune connue. */
  addresses: string[];
}

/** `POST /invite/status { inviteId }` · `POST /invite/cancel { inviteId }` — la même session. */
export type QuickConnectInviteStatus =
  | { status: "waiting"; interval: number }
  /** Un appareil a lu le code : c'est à l'utilisateur de dire si c'est le sien. */
  | { status: "asked"; interval: number; request: QuickConnectLookupReply }
  /** Expirée, fermée, déjà confirmée ou refusée. */
  | { status: "ended" };

/** `POST /join` — sans session : une demande ordinaire, et le code de l'invitation. */
export interface QuickConnectJoinRequest extends QuickConnectInitiateRequest {
  code: string;
  /** La preuve tirée du témoin du QR code ; absente quand le code a été tapé. */
  proof?: string;
}

export interface QuickConnectJoinReply {
  /** Le temps laissé à l'appareil connecté pour confirmer. */
  expiresIn: number;
  interval: number;
  serverId: string;
  serverName: string;
}

/** Ce que `/join` peut refuser : la liste du contrat, et un code qui a déjà servi. */
export type QuickConnectJoinRefusalCode = QuickConnectRefusalCode | "already_used";

/**
 * Ce que signe la preuve : `base64url(HMAC-SHA256(pass, message))`, `pass` pris tel qu'il est écrit dans
 * le lien. Les champs sont de longueur fixe et séparés : aucune autre demande n'a le même message.
 */
export function quickConnectJoinProofMessage(join: Pick<QuickConnectJoinRequest, "code" | "verifier" | "key">): string {
  return ["tentacle-quick-connect-join-v1", join.code, join.verifier, join.key ?? ""].join("\n");
}

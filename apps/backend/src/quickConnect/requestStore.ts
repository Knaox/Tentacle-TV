import crypto from "crypto";
import {
  QUICK_CONNECT_CLAIM_WINDOW_S,
  QUICK_CONNECT_CODE_TTL_S,
  QUICK_CONNECT_SERVER_CODE_LENGTH,
  type QuickConnectAccountSession,
  type QuickConnectDeviceSession,
  type QuickConnectKind,
} from "./quickConnectContract";

/**
 * Les demandes de connexion rapide EN ATTENTE — en mémoire, comme chez
 * Jellyfin : rien au repos, perdues au redémarrage (cinq minutes de vie).
 *
 * Le code DÉSIGNE la demande (qui valide la retrouve par lui) ; l'EMPREINTE du
 * secret la retire (`take`), une seule fois. Le magasin ne voit jamais le
 * secret, ni aucun jeton : une demande validée ne porte que de quoi FABRIQUER
 * la session au retrait (`deliver`) et de quoi défaire ce qui a été préparé si
 * l'appareil ne vient pas (`discard`).
 *
 * Plafonds : `MAX_PENDING` en tout, `MAX_PER_CLIENT` par adresse — un voisin
 * du réseau ne remplit ni la mémoire ni l'espace des codes.
 */

export const MAX_PENDING = 200;
export const MAX_PER_CLIENT = 5;

/** base64url de 32 octets : l'empreinte du secret, la clé publique de l'appareil. */
export const B64URL_32 = /^[A-Za-z0-9_-]{43}$/;

export type DeliveredSession = QuickConnectDeviceSession | QuickConnectAccountSession;

export interface Approval {
  userId: string;
  username: string;
  /** Fabrique la session, au retrait — appelée une fois. */
  deliver: () => Promise<DeliveredSession>;
  /** L'appareil n'est pas venu : défait ce que la validation a préparé. */
  discard: () => Promise<void>;
}

export interface RequestInput {
  kind: QuickConnectKind;
  deviceName: string;
  client?: string;
  deviceId?: string;
  version?: string;
  verifier: string;
  key?: string;
  origin: "local" | "remote";
  via: "server" | "relay";
  /** Le compteur de celui qui demande (adresse réelle, ou le compte qui résout un code du relais). */
  clientBucket: string;
  /** Un code du relais : il est déjà attribué. Sans lui, le magasin tire six chiffres. */
  code?: string;
  /** Relais : la clé qui autorise CE serveur à répondre. */
  relayAnswerKey?: string;
  /** Née d'une invitation (`inviteStore.ts`) : le compte qui a invité, le SEUL à pouvoir la confirmer. */
  invitedBy?: string;
  /** La clé de l'appareil est prouvée par le témoin du QR code (invitation). */
  keyVerified?: boolean;
  /** Le temps laissé pour valider ; sans lui, celui d'un code affiché. */
  ttlSeconds?: number;
}

export interface QuickConnectRequest extends RequestInput {
  id: string;
  code: string;
  createdAt: number;
  expiresAt: number;
  state: "pending" | "approved" | "denied";
  approval?: Approval;
}

export class RequestStore {
  private readonly byId = new Map<string, QuickConnectRequest>();

  constructor(private readonly now: () => number = () => Date.now()) {}

  /** Une demande neuve ; `null` : plafond atteint (ou plus un code libre). */
  create(input: RequestInput): QuickConnectRequest | null {
    this.sweep();
    if (this.byId.size >= MAX_PENDING) return null;
    let mine = 0;
    for (const request of this.byId.values()) if (request.clientBucket === input.clientBucket) mine += 1;
    if (mine >= MAX_PER_CLIENT) return null;
    // Une demande refaite avec la même empreinte remplace la précédente (l'appareil a redemandé).
    const previous = this.findByVerifier(input.verifier);
    if (previous) this.drop(previous);
    const code = input.code ?? this.freshCode();
    if (!code || this.findByCode(code)) return null;
    const createdAt = this.now();
    const request: QuickConnectRequest = {
      ...input,
      id: crypto.randomBytes(16).toString("hex"),
      code,
      createdAt,
      expiresAt: createdAt + (input.ttlSeconds ?? QUICK_CONNECT_CODE_TTL_S) * 1000,
      state: "pending",
    };
    this.byId.set(request.id, request);
    return request;
  }

  findByCode(code: string): QuickConnectRequest | undefined {
    this.sweep();
    for (const request of this.byId.values()) if (request.code === code) return request;
    return undefined;
  }

  findById(id: string): QuickConnectRequest | undefined {
    this.sweep();
    return this.byId.get(id);
  }

  findByVerifier(verifier: string): QuickConnectRequest | undefined {
    this.sweep();
    for (const request of this.byId.values()) if (request.verifier === verifier) return request;
    return undefined;
  }

  /** Valide une demande en attente : l'appareil a `QUICK_CONNECT_CLAIM_WINDOW_S` pour venir. */
  approve(id: string, approval: Approval): QuickConnectRequest | null {
    const request = this.findById(id);
    if (!request || request.state !== "pending") return null;
    request.state = "approved";
    request.approval = approval;
    request.expiresAt = this.now() + QUICK_CONNECT_CLAIM_WINDOW_S * 1000;
    return request;
  }

  /** Refuse une demande : l'appareil l'apprend à son relevé suivant, puis elle disparaît. */
  deny(id: string): QuickConnectRequest | null {
    const request = this.findById(id);
    if (!request || request.state !== "pending") return null;
    request.state = "denied";
    request.expiresAt = Math.min(request.expiresAt, this.now() + 60_000);
    return request;
  }

  /** Retire une demande du magasin (session remise, refus lu). */
  remove(id: string): void {
    this.byId.delete(id);
  }

  /** Oublie ce qui a expiré ; une validation jamais retirée est défaite. */
  sweep(): void {
    const now = this.now();
    for (const request of [...this.byId.values()]) if (request.expiresAt <= now) this.drop(request);
  }

  size(): number {
    return this.byId.size;
  }

  /** Vide le magasin sans rien défaire (essais). */
  clear(): void {
    this.byId.clear();
  }

  private drop(request: QuickConnectRequest): void {
    this.byId.delete(request.id);
    if (request.state === "approved") void request.approval?.discard().catch(() => undefined);
  }

  /** Six chiffres, tirage uniforme, libre parmi les demandes vivantes. */
  private freshCode(): string | null {
    for (let attempt = 0; attempt < 20; attempt += 1) {
      const code = String(crypto.randomInt(10 ** QUICK_CONNECT_SERVER_CODE_LENGTH)).padStart(QUICK_CONNECT_SERVER_CODE_LENGTH, "0");
      let taken = false;
      for (const request of this.byId.values()) if (request.code === code) taken = true;
      if (!taken) return code;
    }
    return null;
  }
}

/** L'empreinte d'un secret, telle que l'appareil l'a donnée à la demande. */
export function verifierOf(secret: string): string {
  return crypto.createHash("sha256").update(secret, "utf8").digest("base64url");
}

/** Le magasin du serveur, balayé toutes les trente secondes même sans trafic. */
export const quickConnectRequests = new RequestStore();
let sweeper: ReturnType<typeof setInterval> | null = null;

export function startQuickConnectSweeper(): void {
  if (sweeper) return;
  sweeper = setInterval(() => quickConnectRequests.sweep(), 30_000);
  sweeper.unref();
}

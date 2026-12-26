import crypto from "crypto";
import { QUICK_CONNECT_SERVER_CODE_LENGTH } from "./quickConnectContract";
import { QUICK_CONNECT_INVITE_TTL_S } from "./quickConnectInvite";

/**
 * Les INVITATIONS de la connexion rapide (« le téléphone scanne l'ordinateur ») — en mémoire, comme les
 * demandes : rien au repos, perdues au redémarrage (trois minutes de vie).
 *
 * Le code désigne l'invitation et ne sert qu'UNE fois : le premier appareil qui le lit la prend (`take`), le
 * suivant est refusé (`used`), même si l'utilisateur dit ensuite « Ce n'est pas moi ». Une invitation ne porte
 * aucun jeton : elle ne fait que relier une demande (`requestStore.ts`) au compte qui a invité.
 */

export const MAX_INVITES = 200;
/** Un ordinateur, une tablette, un navigateur ouverts ensemble ; au-delà, la plus ancienne s'efface. */
export const MAX_INVITES_PER_ACCOUNT = 3;
const PASS_BYTES = 16;

export interface Invite {
  id: string;
  /** Le compte qui a invité : le seul à la relever, à la fermer, à confirmer ce qui en naît. */
  userId: string;
  code: string;
  /** Le témoin, écrit dans le seul QR code. */
  pass: string;
  expiresAt: number;
  /** La demande née de cette invitation ; dès lors, le code a servi. */
  requestId?: string;
}

export class InviteStore {
  private readonly byId = new Map<string, Invite>();

  constructor(private readonly now: () => number = () => Date.now()) {}

  /** Une invitation neuve ; `null` : le serveur en tient déjà trop. */
  open(userId: string): Invite | null {
    this.sweep();
    const mine = [...this.byId.values()].filter((invite) => invite.userId === userId);
    // Une `Map` garde l'ordre d'arrivée : les premières sont les plus anciennes.
    for (const old of mine.slice(0, Math.max(0, mine.length - MAX_INVITES_PER_ACCOUNT + 1))) this.byId.delete(old.id);
    if (this.byId.size >= MAX_INVITES) return null;
    const code = this.freshCode();
    if (!code) return null;
    const invite: Invite = {
      id: crypto.randomBytes(16).toString("hex"),
      userId,
      code,
      pass: crypto.randomBytes(PASS_BYTES).toString("base64url"),
      expiresAt: this.now() + QUICK_CONNECT_INVITE_TTL_S * 1000,
    };
    this.byId.set(invite.id, invite);
    return invite;
  }

  findByCode(code: string): Invite | undefined {
    this.sweep();
    for (const invite of this.byId.values()) if (invite.code === code) return invite;
    return undefined;
  }

  /** Celle de CE compte ; une autre n'existe pas pour lui. */
  findMine(id: string, userId: string): Invite | undefined {
    this.sweep();
    const invite = this.byId.get(id);
    return invite?.userId === userId ? invite : undefined;
  }

  /** Le code a servi : `false` s'il servait déjà. La réponse vit aussi longtemps que la demande. */
  take(id: string, requestId: string, answerBy: number): boolean {
    const invite = this.byId.get(id);
    if (!invite || invite.requestId) return false;
    invite.requestId = requestId;
    invite.expiresAt = Math.max(invite.expiresAt, answerBy);
    return true;
  }

  close(id: string): void {
    this.byId.delete(id);
  }

  size(): number {
    return this.byId.size;
  }

  clear(): void {
    this.byId.clear();
  }

  private sweep(): void {
    const now = this.now();
    for (const invite of [...this.byId.values()]) if (invite.expiresAt <= now) this.byId.delete(invite.id);
  }

  /** Six chiffres, tirage uniforme, libre parmi les invitations vivantes. */
  private freshCode(): string | null {
    const taken = new Set([...this.byId.values()].map((invite) => invite.code));
    for (let attempt = 0; attempt < 20; attempt += 1) {
      const code = String(crypto.randomInt(10 ** QUICK_CONNECT_SERVER_CODE_LENGTH)).padStart(QUICK_CONNECT_SERVER_CODE_LENGTH, "0");
      if (!taken.has(code)) return code;
    }
    return null;
  }
}

export const quickConnectInvites = new InviteStore();

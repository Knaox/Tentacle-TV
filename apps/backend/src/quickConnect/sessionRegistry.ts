import { getPrisma } from "../services/db";
import { hashToken } from "../services/jwt";
import { deleteJellyfinDevice } from "../services/jellyfinQuickConnect";
import { forgetValidatedTokenByHash } from "../middleware/auth";
import type { QuickConnectKind, QuickConnectSessionDto } from "./quickConnectContract";

/**
 * Le REGISTRE des sessions de compte ouvertes par code
 * (`quick_connect_sessions`) : de quoi les montrer à leur compte (« Appareils
 * connectés »), les révoquer, et prévenir le compte qu'un appareil vient de se
 * connecter. Il ne garde ni jeton ni adresse — l'empreinte du jeton seulement,
 * pour reconnaître une déconnexion faite depuis l'appareil lui-même.
 *
 * Révoquer = supprimer l'appareil chez Jellyfin : son jeton et ses sessions
 * meurent avec (`deleteJellyfinDevice`), et la validation gardée en mémoire
 * est oubliée aussitôt.
 */

/** Le type de l'avis au compte (additif : une app d'avant montre son titre et son texte). */
export const QUICK_CONNECT_NOTIFICATION_TYPE = "quick_connect_session";

export interface RecordedSession {
  jellyfinUserId: string;
  username: string;
  deviceName: string;
  kind: QuickConnectKind;
  origin: "local" | "remote";
  jellyfinDeviceId: string;
  accessToken: string;
}

/** Inscrit une session remise, et prévient le compte. Un échec n'empêche jamais la connexion. */
export async function recordQuickConnectSession(session: RecordedSession): Promise<void> {
  const { accessToken, ...row } = session;
  const data = { ...row, tokenHash: hashToken(accessToken) };
  try {
    const prisma = getPrisma();
    // Le même appareil reconnecté remplace sa ligne (Jellyfin a remplacé son jeton).
    await prisma.quickConnectSession.deleteMany({ where: { OR: [{ jellyfinDeviceId: row.jellyfinDeviceId }, { tokenHash: data.tokenHash }] } });
    const created = await prisma.quickConnectSession.create({ data });
    await prisma.notification.create({
      data: {
        jellyfinUserId: row.jellyfinUserId,
        type: QUICK_CONNECT_NOTIFICATION_TYPE,
        title: "Nouvel appareil connecté",
        body: row.origin === "remote" ? `${row.deviceName} — à distance` : row.deviceName,
        refId: created.id,
      },
    });
  } catch (error) {
    console.warn("[quick-connect] registre : session non inscrite —", (error as Error)?.message ?? error);
  }
}

function toDto(row: { id: string; deviceName: string; kind: string; origin: string; username: string; createdAt: Date }): QuickConnectSessionDto {
  return {
    id: row.id,
    deviceName: row.deviceName,
    kind: row.kind as QuickConnectKind,
    origin: row.origin === "remote" ? "remote" : "local",
    username: row.username,
    createdAt: row.createdAt.toISOString(),
  };
}

/** Les sessions d'un compte ; `null` : toutes (un administrateur). */
export async function listQuickConnectSessions(jellyfinUserId: string | null): Promise<QuickConnectSessionDto[]> {
  const rows = await getPrisma().quickConnectSession.findMany({
    where: jellyfinUserId === null ? {} : { jellyfinUserId },
    orderBy: { createdAt: "desc" },
  });
  return rows.map(toDto);
}

/**
 * Révoque une session : celle du compte, ou n'importe laquelle pour un
 * administrateur. `missing` : introuvable (ou pas la sienne) ; `retry` :
 * Jellyfin n'a pas confirmé — la ligne reste, le geste se refait.
 */
export async function revokeQuickConnectSession(id: string, actor: { userId: string; isAdmin: boolean }): Promise<"revoked" | "missing" | "retry"> {
  const prisma = getPrisma();
  const row = await prisma.quickConnectSession.findUnique({ where: { id } });
  if (!row || (!actor.isAdmin && row.jellyfinUserId !== actor.userId)) return "missing";
  if ((await deleteJellyfinDevice(row.jellyfinDeviceId)) === "retry") return "retry";
  forgetValidatedTokenByHash(row.tokenHash);
  await prisma.quickConnectSession.deleteMany({ where: { id } });
  return "revoked";
}

/**
 * L'appareil s'est déconnecté lui-même : sa ligne n'a plus lieu d'être. Ne lève JAMAIS : la
 * déconnexion l'appelle sans l'attendre, et le registre n'est qu'un relevé — une base absente ou
 * en panne (ou une base sans le registre) ne doit pas devenir un rejet non géré.
 */
export async function forgetQuickConnectSession(accessToken: string): Promise<void> {
  try {
    await getPrisma().quickConnectSession.deleteMany({ where: { tokenHash: hashToken(accessToken) } });
  } catch {
    // Rien à faire : la ligne restera listée jusqu'à ce que son jeton soit refusé.
  }
}

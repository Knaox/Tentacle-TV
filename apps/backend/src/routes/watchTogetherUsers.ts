import type { FastifyPluginAsync } from "fastify";
import { requireAuth, type JellyfinUser } from "../middleware/auth";
import { isUserOnline } from "../services/wsManager";
import { getJellyfinUsers } from "../services/watchTogether/usersCache";
import type { WtInvitableUserDto } from "../services/watchTogether/protocol";
import { withoutFamilyGuests } from "../services/family/familyGuestMarkers";
import { accessIn, wtAccessOf } from "../services/watchTogether/accountAccess";
import { wtMayJoin, type WtAccessDto } from "../services/watchTogether/watchTogetherAccess";

/**
 * Watch Together — utilisateurs invitables (REST, préfixe /api/watch-together).
 * Contrairement à GET /api/admin/users (admin-only), cette route est ouverte à
 * tout utilisateur authentifié mais ne projette que le minimum nécessaire à
 * l'invitation (id, nom, avatar, présence) — jamais les politiques/rôles.
 */
export const watchTogetherUsersRoutes: FastifyPluginAsync = async (app) => {
  app.addHook("preHandler", requireAuth);

  /** GET /access — l'accès du compte (`SyncPlayAccess` de sa politique), capacité `watchTogether.access`. */
  app.get("/access", async (request, reply): Promise<WtAccessDto> => {
    const user = (request as any).user as JellyfinUser;
    reply.header("cache-control", "private, no-store");
    return { access: await wtAccessOf(user.userId) };
  });

  /** GET /users — comptes Jellyfin actifs, hors soi-même. */
  app.get("/users", async (request, reply) => {
    const user = (request as any).user as JellyfinUser;
    const users = await getJellyfinUsers();
    if (!users) {
      return reply.status(502).send({ message: "Impossible de contacter Jellyfin" });
    }
    // Un invité de la Famille n'apparaît dans aucune liste.
    const listed = await withoutFamilyGuests(users, (u) => u.id).catch(() => null);
    if (!listed) return reply.status(503).send({ message: "Base de données indisponible" });
    const result: WtInvitableUserDto[] = listed
      // Un compte sans Watch Together (« Interdit ») n'est pas un candidat.
      .filter((u) => !u.isDisabled && u.id !== user.userId && wtMayJoin(accessIn(users, u.id)))
      .map((u) => ({
        id: u.id,
        name: u.name,
        hasAvatar: u.hasAvatar,
        ...(u.hasAvatar && u.imageTag ? { avatarTag: u.imageTag } : {}),
        isOnline: isUserOnline(u.id),
      }))
      .sort((a, b) => Number(b.isOnline) - Number(a.isOnline) || a.name.localeCompare(b.name));
    return result;
  });
};

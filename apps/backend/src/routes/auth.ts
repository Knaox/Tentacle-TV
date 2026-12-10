import type { FastifyBaseLogger, FastifyPluginAsync } from "fastify";
import { z } from "zod";
import { getJellyfinUrl } from "../services/configStore";
import { getPrisma, hasPrisma } from "../services/db";
import { forgetValidatedToken, requireSessionAnyAccess } from "../middleware/auth";
import { hashToken, verifyDeviceToken, verifyImpersonationToken } from "../services/jwt";
import { revokePairedDevice } from "../services/deviceRevocation";
import { endPickerHost } from "../services/family/familyPickerHosts";
import { buildAuthHeader, deviceIdForOpaque } from "../services/jellyfinIdentity";
import { authPasswordRoutes } from "./authPassword";
import { authAccountRoutes } from "./authAccount";
import { authRefreshRoutes } from "./authRefresh";
import { clearAccountEscrowCookie, clearSessionCookie, offerSessionCookie, setSessionCookie } from "./authCookie";
import { closeEscrowedHost, escrowLoggingOut, releaseEscrowOnLogout } from "./family/accountEscrow";
import { jellyfinAuthHeaders } from "../services/jellyfinAuth";
import { requestPageOrigin, syncJellyfinCors } from "../services/jellyfinCorsSync";
import { lockedOutRefusal, loginRefusal } from "../services/accountAccess/connectRefusal";
import { afterPasswordLogin, beforePasswordLogin } from "../services/accountAccess/loginLockout";
import { rememberTokenOwner } from "../services/accountAccess/tokenOwners";
import { ACCOUNT_CONNECT_REFUSAL_STATUS } from "../accountAccess/accountAccessContract";
import { forgetQuickConnectSession } from "../quickConnect/sessionRegistry";

/** La session Jellyfin du compte qui se déconnecte : révoquée, sauf si une TV jumelée d'AVANT
 *  en garde encore une copie. Fonction à part : la route ne fait que dire QUI part. */
async function endJellyfinSession(jellyfinUrl: string, token: string, log: FastifyBaseLogger): Promise<void> {
  // Un jumelage d'AVANT gardait une copie du token Jellyfin du navigateur
  // confirmateur dans paired_devices.jellyfinAccessToken — retirée au
  // premier contact de la TV, qui reçoit alors son propre jeton. Tant
  // qu'une copie reste en base, la révoquer côté Jellyfin couperait cette
  // TV : on se contente d'effacer le cookie, la session Jellyfin survit.
  // Erreur DB → même prudence : le pire ici est une session Jellyfin qui
  // survit, pas des téléviseurs morts.
  let sharedBy = 1;
  try {
    sharedBy = hasPrisma()
      ? await getPrisma().pairedDevice.count({ where: { jellyfinAccessToken: token } })
      : 1;
  } catch { /* prudence : on saute la révocation */ }
  if (sharedBy > 0) {
    log.info(`logout: token Jellyfin partagé par ${sharedBy} appareil(s) jumelé(s) — révocation Jellyfin sautée`);
  } else {
    try {
      await fetch(`${jellyfinUrl}/Sessions/Logout`, {
        method: "POST",
        headers: jellyfinAuthHeaders(token),
        signal: AbortSignal.timeout(5000),
      });
    } catch {
      // Non-blocking: Jellyfin might be unreachable
    }
    // Plus cru sur parole : sans quoi le cache de validation l'accepterait
    // encore cinq minutes (un hôte de profils pourrait renaître).
    forgetValidatedToken(token);
    // Une session ouverte par la connexion rapide quitte la liste « Appareils connectés ».
    if (hasPrisma()) void forgetQuickConnectSession(token);
  }
}

/** Session : ouverture, sortie d'impersonation, fermeture. Le cycle de vie du
 *  compte vit dans `authAccount.ts`, la revalidation dans `authRefresh.ts` et le
 *  mot de passe dans `authPassword.ts` (limite 300 lignes par fichier). */

const loginSchema = z.object({
  username: z.string().min(1),
  password: z.string().min(1),
  // Appareil du client (UUID rangé dans son stockage local, donc un par
  // navigateur et par origine). Optionnel : les clients antérieurs ne
  // l'envoient pas, on retombe alors sur le nom du compte. Le format est
  // contraint car la valeur finit dans un en-tête HTTP.
  deviceId: z.string().regex(/^[A-Za-z0-9_-]{1,64}$/).optional(),
  // Identité affichée du client — le couple que Jellyfin lit dans l'en-tête
  // `MediaBrowser`. Il indexe ses sessions par (DeviceId, Client, compte) : si
  // le token qu'on émet ici ne porte pas le MÊME couple que celui annoncé
  // ensuite par le client, le même lecteur compte pour deux appareils. Les deux
  // restent optionnels — un client antérieur retombe sur les valeurs
  // historiques, au prix du dédoublement qu'il a déjà aujourd'hui.
  //
  // Aucun contrôle de forme : `buildAuthHeader` assainit lui-même ce qui
  // casserait l'en-tête (hors-ASCII, guillemets). Seule la longueur est bridée.
  client: z.string().max(64).optional(),
  device: z.string().max(64).optional(),
});

export const authRoutes: FastifyPluginAsync = async (app) => {
  await app.register(authPasswordRoutes);
  await app.register(authAccountRoutes);
  await app.register(authRefreshRoutes);

  /** POST /api/auth/login — Authenticate via Jellyfin, return token + user. */
  app.post("/login", { config: { rateLimit: { max: 5, timeWindow: 60000 } } }, async (request, reply) => {
    const body = loginSchema.parse(request.body);
    const jellyfinUrl = getJellyfinUrl();
    if (!jellyfinUrl) {
      return reply.status(503).send({ message: "Jellyfin non configuré" });
    }

    try {
      // Une session Jellyfin par (installation, appareil, compte) — cf.
      // jellyfinIdentity. L'appareil vient du CLIENT, d'où le hachage par une
      // clé secrète du serveur : sans lui, quiconque connaîtrait l'appareil
      // d'un autre pourrait, en le rejouant ici, faire révoquer sa session par
      // Jellyfin. Le compte est haché avec, pour que deux comptes ne retombent
      // jamais sur le même identifiant.
      const deviceId = await deviceIdForOpaque("web", body.deviceId ?? body.username, body.username);
      // Le client et l'appareil viennent du CLIENT, pas d'un défaut maison : le
      // token doit porter l'identité sous laquelle ce lecteur se présentera
      // ensuite, sans quoi Jellyfin ouvre une session pour chacune des deux.
      const authHeader = buildAuthHeader({
        device: body.device ?? "Web",
        deviceId,
        client: body.client,
      });
      // Un compte actif au compteur d'essais resté plein repart de 0 (cf. loginLockout).
      await beforePasswordLogin(body.username).catch(() => undefined);
      const res = await fetch(`${jellyfinUrl}/Users/AuthenticateByName`, {
        method: "POST",
        headers: {
          "Content-Type": "application/json",
          "Authorization": authHeader,
        },
        body: JSON.stringify({ Username: body.username, Pw: body.password }),
      });

      if (!res.ok) {
        // 403 de Jellyfin : désactivé, bloqué, hors plage, trop de sessions — dit en mots (cf. connectRefusal).
        const refused = res.status === 403 ? await loginRefusal(body.username) : null;
        if (refused) return reply.status(ACCOUNT_CONNECT_REFUSAL_STATUS).send(refused);
        // Mot de passe faux : Tentacle bloque à la limite, ce que Jellyfin 10.11 ne fait pas.
        const outcome = res.status === 401 ? await afterPasswordLogin(body.username, false).catch(() => null) : null;
        if (outcome === "lockedOut") return reply.status(ACCOUNT_CONNECT_REFUSAL_STATUS).send(lockedOutRefusal());
        const status = res.status === 401 ? 401 : 400;
        return reply.status(status).send({ message: "Identifiants invalides" });
      }

      const data = await res.json();
      void afterPasswordLogin(body.username, true).catch(() => undefined);
      if (data?.User?.Id) {
        rememberTokenOwner(data.AccessToken, { userId: data.User.Id, username: data.User.Name, isAdmin: data.User.Policy?.IsAdministrator === true });
      }

      // Le cookie httpOnly de la page web — à un navigateur seulement : une app
      // native le garderait et le renverrait même dans la session d'un profil.
      offerSessionCookie(request, reply, data.AccessToken);
      // Une réserve de la Famille laissée par une session d'avant ne survit jamais à une connexion.
      clearAccountEscrowCookie(reply);
      // L'adresse de la maison par laquelle on se connecte entre dans les CorsHosts
      // de Jellyfin (une origine publique inconnue, jamais) : sans attendre.
      void syncJellyfinCors({ requestOrigin: requestPageOrigin(request) });

      return {
        AccessToken: data.AccessToken,
        User: data.User,
        ServerId: data.ServerId,
        // L'identifiant d'appareil réellement présenté à Jellyfin. Le client
        // l'adopte pour son propre en-tête : le `client` ci-dessus ne suffit
        // pas, les deux axes de l'index de session doivent coïncider.
        DeviceId: deviceId,
      };
    } catch {
      return reply.status(502).send({ message: "Impossible de contacter Jellyfin" });
    }
  });

  /** POST /api/auth/impersonate/stop — Quitte le mode impersonation (web).
   *  Restaure le cookie admin sauvegardé au démarrage de l'impersonation.
   *  Volontairement hors de /api/admin : la session active porte un token
   *  d'impersonation (isAdmin=false) qui ne passerait pas requireAdmin.
   *  Pas d'escalade possible : on ne fait que réécrire tentacle_token avec
   *  un cookie httpOnly que ce même navigateur possédait déjà. */
  app.post("/impersonate/stop", async (request, reply) => {
    const cookies = (request as any).cookies as Record<string, string | undefined> | undefined;
    const adminToken = cookies?.tentacle_admin_token;

    // Clients Bearer (desktop) : le token admin est restauré côté client,
    // l'appel ne sert qu'à confirmer la fin du mode. On exige quand même un
    // token d'impersonation valide pour éviter les appels anonymes.
    if (!adminToken) {
      const bearer = request.headers.authorization?.slice(7) ?? "";
      const impersonation = bearer ? await verifyImpersonationToken(bearer) : null;
      if (!impersonation) {
        return reply.status(400).send({ message: "Aucune impersonation en cours" });
      }
      return { success: true };
    }

    setSessionCookie(reply, adminToken);
    clearSessionCookie(reply, "tentacle_admin_token");
    return { success: true };
  });

  /** POST /api/auth/logout — Invalidate Jellyfin session + clear cookie. */
  // Ouverte à un compte bloqué (désactivé, hors plage) : il doit pouvoir partir.
  // Le web en session de profil : son compte, en réserve, part avec (`accountEscrow.ts`).
  app.post("/logout", { preHandler: [releaseEscrowOnLogout, requireSessionAnyAccess], onResponse: closeEscrowedHost }, async (request, reply) => {
    const jellyfinUrl = getJellyfinUrl();
    const authHeader = request.headers.authorization;
    const token = escrowLoggingOut(request)
      || authHeader?.slice(7)
      || (request as any).cookies?.tentacle_token;

    // Un appareil jumelé qui se déconnecte se déjumelle : sa sortie vaut
    // révocation, comme `POST /api/pair/self/revoke`.
    if (token && (await verifyDeviceToken(token))) {
      await revokePairedDevice({ tokenHash: hashToken(token) }, "self");
      return { success: true };
    }

    // La Famille sur le bureau : se déconnecter du compte sur cet appareil
    // coupe ses sessions de profil (son hôte), avant la réponse.
    if (token) await endPickerHost(token).catch(() => false);

    if (jellyfinUrl && token) await endJellyfinSession(jellyfinUrl, token, request.log);

    clearSessionCookie(reply);
    return { success: true };
  });
};

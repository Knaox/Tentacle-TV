import type { FastifyPluginAsync } from "fastify";
import { hostLanAddress } from "../setup/jellyfin/hostLanAddress";
import { getJellyfinUrl } from "../services/configStore";
import { getMaxResumePct } from "../services/jellyfinSystemConfig";
import { requireAuth } from "../middleware/auth";
import { verifyDeviceToken } from "../services/jwt";
import { resolvePairedDeviceToken } from "../services/deviceTokenHealth";
import { pairedJellyfinDeviceId } from "../services/deviceSessions/deviceAuth";
import { isPrivateIp, getRealClientIp } from "../services/networkUtils";
import { BACKEND_VERSION } from "../services/version";
import { jellyfinAcceptsLegacyAuth } from "../services/jellyfinLegacyAuth";
import { familyCapability } from "../services/family/familyConfig";
import { isPickerProfileSession } from "../services/family/familyPickerHosts";
import { serverAddresses } from "../remoteAccess/serverAddresses";
import { directMediaBaseUrl, pairingUrl } from "../remoteAccess/exposure";
import { declaredServerCapabilities } from "../serverCapabilities/declaredCapabilities";
import { quickConnectFeatures, serverIdentity } from "../quickConnect/quickConnectSettings";

const DEMO_MODE = process.env.DEMO_MODE === "true";

export const configRoutes: FastifyPluginAsync = async (app) => {
  app.get("/config", async (request) => {
    const clientIsPrivate = isPrivateIp(getRealClientIp(request));
    // L'identité PUBLIQUE du serveur (additif) : ce qu'un appareil vérifie après l'avoir trouvé sur le réseau.
    const identity = await serverIdentity().catch(() => null);
    return {
      version: BACKEND_VERSION,
      brandName: "Tentacle TV",
      ...(identity ?? {}),
      features: {
        downloads: false,
        demo: DEMO_MODE,
        // La Famille : absente d'un serveur d'avant — les clients n'en montrent rien.
        family: familyCapability(),
        // La connexion rapide (`account.quickConnect`) : ce que l'administration laisse allumé.
        quickConnect: quickConnectFeatures(),
      },
      // Ce que ce serveur sait faire (`serverCapabilities.ts`) : un client ne
      // montre rien de ce qui n'y figure pas. Absent d'un serveur d'avant 1.24.0.
      capabilities: declaredServerCapabilities(),
      // URL publique canonique du serveur (domaine fronté par le worker Cloudflare).
      // Utilisée au jumelage TV pour ne PAS graver l'adresse locale/interne du
      // confirmateur (window.location.origin = tauri.localhost sur desktop, ou URL
      // LAN/DNS privé) qui n'est joignable que depuis le réseau interne.
      // Coupé (« Accès depuis l'extérieur »), l'adresse privée de ce serveur ; rien
      // de réglé, celle par laquelle ce client du réseau local nous joint : le
      // jumelage reste possible, et la TV grave une adresse qu'elle joint (`exposure.ts`).
      publicUrl: pairingUrl({ clientIsPrivate, protocol: request.protocol, host: request.host, lanAddress: hostLanAddress() }),
      // Les adresses locales et publiques (Tentacle, Jellyfin) — les locales au seul réseau local.
      addresses: serverAddresses(clientIsPrivate),
    };
  });

  /**
   * GET /api/config/autoplay — Seuil « vu » de l'auto-play, POLLÉ par les
   * lecteurs pendant une lecture active : le MaxResumePct de Jellyfin (cache
   * serveur 30 s → une mise à jour dans Jellyfin est prise en compte en
   * ≤ ~60 s sans spammer son API). Il n'y a plus d'interrupteur serveur : le
   * déclenchement lui-même est un réglage PAR COMPTE (/api/preferences/playback).
   */
  app.get("/config/autoplay", async () => {
    return { maxResumePct: await getMaxResumePct() };
  });

  /** GET /api/config/streaming — Client-specific streaming config (IP-aware). */
  app.get("/config/streaming", { preHandler: [requireAuth] }, async (request) => {
    // Extract bearer token and determine type
    const authHeader = request.headers.authorization;
    const bearerToken = authHeader?.startsWith("Bearer ") ? authHeader.slice(7) : null;
    const isPairedDevice = bearerToken?.includes(".") && bearerToken.split(".").length === 3;
    const payload = isPairedDevice && bearerToken ? await verifyDeviceToken(bearerToken) : null;

    // L'identifiant Jellyfin qu'un appareil jumelé doit adopter : celui que le
    // canal de session présente pour lui (`deviceSessions/deviceAuth.ts`).
    // Adopté, ses propres requêtes et le canal touchent la MÊME session — c'est
    // elle que le tableau de bord pilote. Donné même direct coupé : par le
    // proxy aussi, la TV présente sa propre identité.
    const deviceId = payload && bearerToken ? await pairedJellyfinDeviceId(bearerToken).catch(() => null) : null;
    const disabled = {
      directStreaming: { enabled: false, mediaBaseUrl: null, jellyfinToken: null, ...(deviceId && { deviceId }) },
    };

    // Une session de profil du BUREAU ne reçoit JAMAIS de jeton Jellyfin : la
    // personne au clavier repartirait avec un vrai jeton du compte du profil
    // (celui d'un administrateur, ouvert sans PIN par un membre…). Tout passe
    // par Tentacle et ses gardes (docs/FAMILLE.md, « Le bureau »). Base muette :
    // pas de jeton non plus.
    if (payload?.scope === "profile" && (await isPickerProfileSession(payload.pairingId).catch(() => true))) {
      return disabled;
    }

    // L'adresse privée suffit (réseau local) ; hors de la maison, la publique
    // seulement si elle est réglée ET publiée — sinon la lecture passe par Tentacle.
    const clientIp = getRealClientIp(request);
    const mediaBaseUrl = directMediaBaseUrl(isPrivateIp(clientIp));
    if (!mediaBaseUrl) return disabled;

    // Un client qui ne sait parler à Jellyfin qu'en X-Emby-Token / api_key (les
    // versions d'avant Jellyfin 12) n'a pas le direct si Jellyfin les refuse :
    // chacun de ses appels directs vaudrait un 401. Il reste sur le proxy, qui
    // traduit. Les clients à jour l'annoncent par `?jellyfinAuth=modern`.
    const modernClient = (request.query as { jellyfinAuth?: string } | undefined)?.jellyfinAuth === "modern";
    if (!modernClient && !(await jellyfinAcceptsLegacyAuth())) {
      request.log.info("Direct streaming refuse a un client ancien : Jellyfin n'accepte plus l'auth heritee");
      return disabled;
    }

    // Server-side health check: verify Jellyfin is running.
    // Use the internal Jellyfin URL (not mediaBaseUrl) because the backend may
    // not be able to reach the public URL from Docker (hairpin NAT / DNS).
    const jellyfinHealthUrl = getJellyfinUrl();
    if (jellyfinHealthUrl) {
      try {
        const hc = await fetch(`${jellyfinHealthUrl}/System/Info/Public`, {
          signal: AbortSignal.timeout(3000),
        });
        if (!hc.ok) {
          request.log.warn({ jellyfinHealthUrl, status: hc.status }, "Direct streaming health check failed");
          return disabled;
        }
      } catch (err) {
        request.log.warn({ jellyfinHealthUrl, err }, "Direct streaming health check unreachable");
        return disabled;
      }
    }

    let jellyfinToken: string | null = null;

    if (isPairedDevice && bearerToken) {
      // Appareil jumelé : son jeton Jellyfin PROPRE, frappé pour lui au besoin
      // (cf. `resolvePairedDeviceToken`). `null` — Quick Connect coupé,
      // Jellyfin injoignable — est un MODE, pas une panne : la TV lit par le
      // proxy. Plus de `tokenExpired` : aucun jeton n'est plus attendu d'un
      // appareil frère.
      if (payload) jellyfinToken = await resolvePairedDeviceToken(bearerToken, payload.userId);
    } else {
      // Web user: their bearer token IS the Jellyfin token
      jellyfinToken = bearerToken;
    }

    request.log.info({ clientIp, private: isPrivateIp(clientIp), mediaBaseUrl }, "Direct streaming active");

    return {
      directStreaming: {
        enabled: true,
        mediaBaseUrl,
        jellyfinToken,
        ...(deviceId && { deviceId }),
      },
    };
  });
};

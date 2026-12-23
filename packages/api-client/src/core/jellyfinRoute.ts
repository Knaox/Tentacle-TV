/**
 * LA ROUTE VERS JELLYFIN — décidée par le CŒUR (`session/route`), APPLIQUÉE
 * ici par le TypeScript qui parle encore à Jellyfin (`JellyfinClient`).
 *
 * Le cœur dit, pour SA session : Jellyfin en direct (session directe, ou
 * serveur Tentacle qui publie une adresse joignable d'ici), ou le relais du
 * serveur (`<serveur>/api/jellyfin` : web, TV jumelée, profil, compte
 * restreint, Jellyfin injoignable). Ce module n'en décide RIEN : il retient la
 * dernière vue du cœur et dit à un client quelle adresse employer, sous quelle
 * forme d'autorisation.
 *
 * Un client dont l'adresse ne correspond pas à la session du cœur (cœur absent,
 * session pas encore relue après une connexion écrite par l'app) garde l'adresse
 * que l'app lui a donnée, et sa forme se lit sur elle (`isTentacleProxy`) :
 * jamais le jeton d'une session envoyé au Jellyfin d'une autre.
 *
 * FEUILLE : aucun effet au chargement, rien des crochets — `jellyfin.ts` et
 * `directRoute.ts` le lisent ; `jellyfinRouteSync.ts` le remplit.
 */
import type { JellyfinRouteView } from "@tentacle-tv/core/generated/JellyfinRouteView";

/** La base du relais d'un serveur Tentacle (`…/api/jellyfin`) — la FORME d'une adresse, lue seulement sans réponse du cœur. */
const TENTACLE_PROXY_PATH = /\/api\/jellyfin$/;

export function isTentacleProxy(baseUrl: string): boolean {
  return TENTACLE_PROXY_PATH.test(baseUrl);
}

let route: JellyfinRouteView | null = null;
const listeners = new Set<() => void>();

interface RouteReporter {
  failed: () => void;
  networkChanged: () => void;
}
let reporter: RouteReporter | null = null;

/** Ce que le cœur vient de dire de la route (`null` : pas de cœur, ou plus de session). */
export function noteJellyfinRoute(next: JellyfinRouteView | null): void {
  route = next;
  for (const listener of [...listeners]) listener();
}

/** La dernière route dite par le cœur. */
export function getJellyfinRoute(): JellyfinRouteView | null {
  return route;
}

export function subscribeJellyfinRoute(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

/** Branché par `jellyfinRouteSync.ts` quand la porte du cœur est prête. */
export function provideJellyfinRouteReporter(next: RouteReporter | null): void {
  reporter = next;
}

/** Une requête en direct n'a pas trouvé Jellyfin : le cœur bascule sur le relais et revoit la route. */
export function reportJellyfinRouteFailed(): void {
  reporter?.failed();
}

/** Le réseau de l'appareil a changé (Wi-Fi, données mobiles, VPN) : le cœur revoit la route. */
export function reportNetworkChanged(): void {
  reporter?.networkChanged();
}

export interface AppliedJellyfinRoute {
  /** Où envoyer la requête. */
  baseUrl: string;
  /** Vrai : le relais du serveur (`X-Emby-*`) ; faux : Jellyfin lui-même (`Authorization: MediaBrowser`). */
  proxy: boolean;
  /** Le relais vers lequel se replier si Jellyfin en direct ne répond pas ; `null` : aucun. */
  relayUrl: string | null;
}

const trimmed = (url: string): string => url.replace(/\/+$/, "");
const sameUrl = (a: string | null | undefined, b: string): boolean =>
  typeof a === "string" && trimmed(a).toLowerCase() === trimmed(b).toLowerCase();

/** La route à employer pour un client que l'app a monté sur `appBaseUrl`. */
export function jellyfinRouteFor(appBaseUrl: string): AppliedJellyfinRoute {
  const base = trimmed(appBaseUrl);
  const view = route;
  // La session du cœur EST celle de ce client (son relais) : le cœur décide.
  if (view && view.relayUrl && sameUrl(view.relayUrl, base)) {
    const direct = view.kind === "direct" && view.baseUrl ? trimmed(view.baseUrl) : null;
    return direct ? { baseUrl: direct, proxy: false, relayUrl: base } : { baseUrl: base, proxy: true, relayUrl: null };
  }
  // Session directe du cœur, ou adresse directe qu'il a lui-même donnée.
  if (view && view.kind === "direct" && sameUrl(view.baseUrl, base)) {
    return { baseUrl: base, proxy: false, relayUrl: view.relayUrl ? trimmed(view.relayUrl) : null };
  }
  // TRANSITION — le cœur ne parle pas (encore) de cette adresse : sa forme fait foi.
  return { baseUrl: base, proxy: isTentacleProxy(base), relayUrl: null };
}

/**
 * Une adresse DÉJÀ fabriquée sur `baseUrl` (un flux, une planche) : parle-t-elle
 * au relais (`api_key`, route du mandataire) ou à Jellyfin lui-même (`ApiKey`) ?
 * Le cœur le sait pour les adresses de sa session ; sinon, la forme de l'adresse.
 */
export function isRelayBase(baseUrl: string): boolean {
  const view = route;
  if (view?.relayUrl && sameUrl(view.relayUrl, baseUrl)) return true;
  if (view?.kind === "direct" && sameUrl(view.baseUrl, baseUrl)) return false;
  return isTentacleProxy(trimmed(baseUrl));
}

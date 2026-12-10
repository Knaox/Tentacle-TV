import { isIP } from "net";
import type { Deployment } from "../deployment";
import { isLoopbackName } from "./addressGuard";
import { trimTrailingSlashes } from "../../utils/trailingSlashes";

/**
 * L'adresse de Jellyfin que les APPLICATIONS recevront (lecture directe,
 * `jellyfin_private_url`, `GET /api/config`). Ce n'est PAS celle par laquelle
 * le serveur joint Jellyfin : dans la pile complète, celle-là est un nom du
 * réseau Docker (`http://jellyfin:8096`) qu'aucun téléphone ne résout.
 *
 * La règle : l'hôte par lequel l'administrateur a ouvert l'assistant (il joint
 * cette machine, ses appareils aussi) et le port réellement publié.
 *
 *  - le Jellyfin de la pile complète : `JELLYFIN_HOST_PORT`, et rien si la
 *    pile ne le déclare pas — jamais 8096 supposé ;
 *  - ailleurs : l'adresse du Jellyfin choisi, sauf si elle ne vaut que pour
 *    le serveur (boucle locale, `host.docker.internal`, nom Docker sans point,
 *    passerelle du conteneur) — l'hôte y est remplacé par celui du
 *    navigateur, le port gardé.
 *  - le navigateur sur la machine même du serveur (`localhost`, l'app
 *    Windows qui ouvre l'assistant) et le serveur hors conteneur : son hôte
 *    n'est joignable de personne d'autre, l'adresse principale de la machine
 *    (`lanAddress`) le remplace.
 *
 * Proposée seulement : l'administrateur la revoit au récapitulatif.
 */
export interface ClientUrlInput {
  deployment: Pick<Deployment, "siblingUrl" | "jellyfinHostPort">;
  /** L'hôte de la requête (`request.hostname`), sans port. */
  browserHost: string | undefined;
  /** L'adresse par laquelle le serveur joint ce Jellyfin (absente : pas encore choisi). */
  jellyfinUrl?: string | null;
  /** La passerelle du conteneur : l'hôte Docker vu du pont, injoignable d'un téléphone. */
  gateway?: string | null;
  /** L'adresse principale de la machine (`primaryLanAddress`), seulement hors conteneur. */
  lanAddress?: string | null;
}

/** Un hôte que seul le serveur sait joindre. */
export function isServerOnlyHost(hostname: string): boolean {
  const host = hostname.toLowerCase().replace(/^\[(.*)\]$/, "$1");
  if (isLoopbackName(host) || host === "host.docker.internal" || host === "host.containers.internal") return true;
  return isIP(host) === 0 && !host.includes(".");
}

/** L'hôte du navigateur, propre à entrer dans une URL ; `null` s'il est absent ou douteux. */
export function cleanBrowserHost(raw: string | undefined): string | null {
  const host = raw?.trim().toLowerCase().replace(/^\[(.*)\]$/, "$1");
  if (!host || host.length > 253) return null;
  if (isIP(host) === 6) return `[${host}]`;
  return /^[a-z0-9.-]+$/.test(host) ? host : null;
}

/** L'hôte du navigateur, ou l'adresse principale de la machine s'il n'est que la boucle locale. */
export function reachableBrowserHost(browserHost: string | undefined, lanAddress: string | null | undefined): string | undefined {
  return browserHost && lanAddress && isLoopbackName(browserHost) ? lanAddress : browserHost;
}

export function clientJellyfinUrl(input: ClientUrlInput): string | null {
  const browser = cleanBrowserHost(reachableBrowserHost(input.browserHost, input.lanAddress));
  const sibling = input.deployment.siblingUrl;
  if (sibling && (!input.jellyfinUrl || input.jellyfinUrl === sibling)) {
    const port = input.deployment.jellyfinHostPort;
    return browser && port ? `http://${browser}:${port}` : null;
  }
  if (!input.jellyfinUrl) return null;
  let url: URL;
  try {
    url = new URL(input.jellyfinUrl);
  } catch {
    return null;
  }
  if (!isServerOnlyHost(url.hostname) && url.hostname !== input.gateway) return input.jellyfinUrl;
  if (!browser) return null;
  url.hostname = browser;
  return trimTrailingSlashes(url.toString());
}

/**
 * Une requête de l'app vers Jellyfin, par la route que le CŒUR a choisie
 * (`core/jellyfinRoute.ts`) : Jellyfin en direct quand le serveur Tentacle le
 * publie joignable d'ici, sinon le relais. En direct À CÔTÉ d'un serveur, une
 * panne réseau rend la main au relais aussitôt — la requête y est rejouée — et
 * le cœur l'apprend : il passe au relais et revoit la route plus tard.
 */
import { jellyfinRouteFor, reportJellyfinRouteFailed } from "../core/jellyfinRoute";
import { fetchWithRetry, type FetchWithRetryOptions, type FetchWithRetryState } from "./fetchWithRetry";
import { JellyfinError } from "./types";

export type RoutedFetchOptions = Omit<FetchWithRetryOptions, "baseUrl" | "tentacleProxy" | "firstLeg">;

/** Notre propre délai dépassé (`fetchWithTimeout`) : la requête est peut-être arrivée. */
function timedOut(error: unknown): boolean {
  return error instanceof Error && error.message === "RequestTimeout";
}

export async function routedFetch<T>(appBaseUrl: string, opts: RoutedFetchOptions, state: FetchWithRetryState): Promise<T> {
  const route = jellyfinRouteFor(appBaseUrl);
  if (!route.relayUrl) return fetchWithRetry<T>({ ...opts, baseUrl: route.baseUrl, tentacleProxy: route.proxy }, state);
  try {
    return await fetchWithRetry<T>({ ...opts, baseUrl: route.baseUrl, tentacleProxy: false, firstLeg: true }, state);
  } catch (error) {
    // Jellyfin a répondu (un refus, une erreur) : la route n'y est pour rien.
    if (error instanceof JellyfinError) throw error;
    reportJellyfinRouteFailed();
    const method = (opts.init?.method ?? "GET").toUpperCase();
    // Une écriture partie dans le délai a peut-être abouti : jamais de doublon.
    if (method !== "GET" && method !== "HEAD" && timedOut(error)) throw error;
    return fetchWithRetry<T>({ ...opts, baseUrl: route.relayUrl, tentacleProxy: true }, state);
  }
}

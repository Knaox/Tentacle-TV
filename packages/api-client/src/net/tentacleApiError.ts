import { inDirectSession } from "../core/directSession";

/**
 * L'erreur d'un appel backend, avec son CODE. Sans lui, un appelant ne peut
 * pas distinguer un réseau coupé (qui se répare tout seul, on retente) d'une
 * réponse 5xx (le serveur a compris et refuse, le marteler n'y changera rien).
 * `status` vaut 0 quand `fetch` lui-même a échoué — aucune réponse n'est venue.
 */
export class TentacleApiError extends Error {
  readonly status: number;
  /** Les en-têtes de la réponse refusée (`Retry-After`…) ; `null` sans réponse. */
  readonly headers: Headers | null;

  constructor(message: string, status: number, headers: Headers | null = null) {
    super(message);
    this.name = "TentacleApiError";
    this.status = status;
    this.headers = headers;
  }
}

/**
 * TRANSITION — la session est DIRECTE (un Jellyfin, sans serveur Tentacle) : il
 * n'y a personne à qui envoyer cet appel. Le filet de `tentacleApiFetch` : rien
 * ne part sur le réseau, même d'un crochet que sa garde (`useFunctionHere`) ne
 * couvre pas encore. Ni une panne (`status` 0 sans « Network request failed » :
 * la sonde de connectivité ne s'en mêle pas), ni un refus du serveur.
 */
export class NoTentacleServerError extends TentacleApiError {
  constructor(apiPath: string) {
    super(`no_tentacle_server ${apiPath.split("?")[0]}`, 0);
    this.name = "NoTentacleServerError";
  }
}

/**
 * TRANSITION — le filet commun de tout ce qui parle au serveur Tentacle : en
 * session directe, l'appel est refusé AVANT le réseau. Les adresses et les
 * jetons posés par une session précédente (`set…BackendUrl`, `set…Token`)
 * restent en mémoire du module : sans ce filet, un appel non gardé partirait
 * vers l'ANCIEN serveur.
 */
export function refuseWithoutTentacleServer(apiPath: string): void {
  if (inDirectSession()) throw new NoTentacleServerError(apiPath);
}

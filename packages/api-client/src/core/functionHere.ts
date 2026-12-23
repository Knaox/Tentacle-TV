/**
 * TRANSITION — « cette fonction existe-t-elle ICI ? »
 *
 * Une garde par FONCTION, jamais un test du mode : un écran demande
 * `useFunctionHere("notifications.inbox")`, pas « suis-je en direct ? ». La
 * réponse vient de l'état des fonctions du cœur (`capabilities/features`) :
 *
 * - session DIRECTE : la fonction est là si le cœur la dit `available` ; une
 *   fonction qu'il ne déclare pas encore et que seul le serveur Tentacle rend
 *   (`SERVER_ONLY_FUNCTIONS`) n'y est pas — ni requête, ni erreur, ni bouton ;
 * - session avec un serveur Tentacle, ou pas de cœur : `true`. Rien ne change
 *   d'un pixel : les gardes d'aujourd'hui (`useServerCapability`, réglages,
 *   droits) continuent de décider, derrière celle-ci.
 *
 * C'est du TypeScript de transition. Deux choses le feront disparaître :
 * 1. chaque clé de `SERVER_ONLY_FUNCTIONS` rejoint le registre du cœur
 *    (`features.rs` de son domaine) — la ligne s'en va d'ici, les appelants ne
 *    bougent pas ;
 * 2. les requêtes du domaine passent par le cœur, qui choisit le fournisseur :
 *    la garde elle-même s'en va avec le crochet qu'elle protège.
 */
import { useSyncExternalStore } from "react";
import { getCoreFeatures, subscribeCoreFeatures } from "./coreFeatures";
import { inDirectSession, subscribeDirectSession } from "./directSession";

/**
 * Ce que SEUL le serveur Tentacle rend aujourd'hui, et que le registre du cœur
 * ne déclare pas encore. Liste FERMÉE : une garde nouvelle y ajoute sa clé
 * (`domaine.fonction`, la forme des clés du cœur).
 */
export const SERVER_ONLY_FUNCTIONS = [
  // Le serveur lui-même : sa configuration (et ses capacités), la voie de streaming qu'il confie.
  "server.config",
  "server.streamingConfig",
  // Les préférences que le serveur Tentacle est seul à garder TELLES QUE ses routes les rendent : langues par
  // bibliothèque et par contenu, mise en page de l'accueil, réglages des recommandations. (Les préférences du
  // compte — rappels masqués, langue, lecture, « Vous regardez encore ? » — passent par le cœur :
  // `account.preferences`.)
  "account.serverPreferences",
  // La gestion du compte Tentacle (ses droits) : mot de passe, suppression, invitations, sessions, jumelage
  // d'une TV, notifications poussées, support.
  "account.manage",
  // Ce que le serveur calcule ou garde.
  "library.heroArtwork",
  "discovery.saga",
  "discovery.watchProviders",
  // Ce que le moteur de reco du SERVEUR garde : personnes aimées, démarrage à froid, « Affiner ».
  // (La page « Pour vous » elle-même est au cœur : `discovery.forYou`.)
  "reco.forYou",
  "stats.watch",
  "notifications.inbox",
  "share.links",
] as const;

export type ServerOnlyFunction = (typeof SERVER_ONLY_FUNCTIONS)[number];

/** Les clés que le registre du cœur déclare déjà, et que des gardes lisent. */
export type CoreFunction =
  | "account.preferences"
  | "account.pairTv"
  | "library.personalRating"
  | "discovery.forYou"
  | "discovery.trendingNow"
  | "discovery.outsideLibrary"
  | "discovery.dismiss"
  | "discovery.trailerRelay"
  | "discovery.trailerPreview"
  | "discovery.trailerHint"
  | "extensions.titles"
  | "extensions.search"
  | "extensions.navigation"
  | "octave.library";

export type FunctionKey = ServerOnlyFunction | CoreFunction;

/** La fonction `key` existe-t-elle ici ? (hors React : fonctions de requête, effets, modules) */
export function functionHere(key: FunctionKey): boolean {
  // Un serveur Tentacle, ou pas de cœur : le chemin d'aujourd'hui, inchangé.
  if (!inDirectSession()) return true;
  // En direct, le cœur dit ce qu'il sait rendre ; ce qu'il ne déclare pas est au serveur seul.
  return getCoreFeatures().byKey.get(key)?.available === true;
}

function subscribe(listener: () => void): () => void {
  const offFeatures = subscribeCoreFeatures(listener);
  const offSession = subscribeDirectSession(listener);
  return () => {
    offFeatures();
    offSession();
  };
}

/** La fonction `key` existe-t-elle ici ? Suivie par React. */
export function useFunctionHere(key: FunctionKey): boolean {
  const read = (): boolean => functionHere(key);
  return useSyncExternalStore(subscribe, read, read);
}

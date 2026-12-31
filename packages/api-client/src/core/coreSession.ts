/**
 * La SESSION du cœur, tenue au pas de celle de l'application.
 *
 * Tant que la connexion reste écrite par le TypeScript (mode serveur : écran
 * de connexion, jumelage, bascule de profil), le cœur ne l'apprend que par le
 * stockage : il RELIT la session (`session/restore`) au démarrage, puis chaque
 * fois que l'app en change une clé. Une connexion DIRECTE, elle, est ouverte
 * par le cœur : c'est lui qui écrit les clés, et l'app qui l'apprend
 * (`session/changed`).
 *
 * - `startCoreSession` : réglages (adresse du serveur pour le web, langue) puis
 *   première relecture. AVANT cet appel, le cœur ne lit rien et ne demande rien
 *   au réseau, quoi que l'app écrive : une session relue lui fait interroger le
 *   serveur, et sonder les adresses directes de Jellyfin tant qu'aucune ne
 *   répond — à n'allumer que si quelqu'un s'en sert ;
 * - `coreHostStorage` : le stockage de l'app tel que le cœur le voit — ses
 *   propres écritures ne provoquent pas de relecture ;
 * - `sessionKeyWritten` / `onUserChange` : l'app a écrit → une relecture,
 *   regroupée (jeton puis compte s'écrivent d'affilée) ; d'ici là, une question
 *   posée au cœur ATTEND (`sessionCatchUp.ts`) : elle serait servie au nom du
 *   compte ou du profil d'avant ;
 * - `useCoreSession` : la vue de la session (jamais le jeton).
 */
import { useSyncExternalStore } from "react";
import type { HostStorage } from "@tentacle-tv/core";
import type { SessionView } from "@tentacle-tv/core/generated/SessionView";
import { notifyUserChange, onUserChange } from "../hooks/useUserId";
import { askCore } from "./askCore";
import { onCoreDoorReady, whenCoreDoorSettled } from "./coreDoorStore";
import { noteCoreSessionProviders } from "./directSession";
import { attachJellyfinRoute, refreshJellyfinRoute } from "./jellyfinRouteSync";
import { isCatchingUp, noteSessionCatchUp } from "./sessionCatchUp";

/** Les clés qui portent la session (`session/store.rs`) : y écrire, c'est en changer. */
export const CORE_SESSION_KEYS: ReadonlySet<string> = new Set([
  "tentacle_user",
  "tentacle_token",
  "tentacle_server_url",
  "tentacle_direct_session",
]);

export interface CoreSessionSettings {
  /** Web : l'adresse du serveur (l'origine de la page) — il n'a pas de `tentacle_server_url`. */
  serverUrl?: string | null;
  /** La langue de l'interface, pour les requêtes du cœur. */
  language?: string | null;
}

let view: SessionView | null = null;
const listeners = new Set<() => void>();

/** Quelqu'un se sert-il de la session du cœur ? Tant que non, il n'en tient aucune. */
let started = false;
let settings: CoreSessionSettings = {};
let settingsSent = true;
let running: Promise<SessionView | null> | null = null;
let again = false;
let coreWrites = 0;
/** Les écritures de l'app que la plateforme n'a peut-être pas encore prises. */
const landing: PromiseLike<unknown>[] = [];

function setView(next: SessionView | null): void {
  view = next;
  // Ce que le mode en cours sait rendre en dépend (`functionHere`).
  noteCoreSessionProviders(next ? next.providers : null);
  for (const listener of [...listeners]) listener();
}

async function restoreOnce(): Promise<SessionView | null> {
  const door = await whenCoreDoorSettled();
  if (!door) return null;
  if (!settingsSent) {
    settingsSent = true;
    await askCore(door, {
      domain: "session",
      type: "configure",
      serverUrl: settings.serverUrl ?? null,
      language: settings.language ?? null,
      requestTimeoutMs: null,
      offline: null,
    });
  }
  const answer = await askCore(door, { domain: "session", type: "restore" });
  // La vue arrive aussi par `session/changed` ; la réponse la confirme.
  if (answer.ok) setView(answer.data);
  // La route vers Jellyfin de cette session (elle suit ensuite par évènements).
  void refreshJellyfinRoute(door);
  return answer.ok ? answer.data : view;
}

/** Fait relire au cœur la session du stockage. Une relecture à la fois : une demande arrivée pendant ce temps en vaut une de plus, pas dix. */
export function restoreCoreSession(): Promise<SessionView | null> {
  if (running) {
    again = true;
    return running;
  }
  running = restoreOnce()
    .catch(() => view)
    .then((result) => {
      running = null;
      if (!again) return result;
      again = false;
      return restoreCoreSession();
    });
  return running;
}

/** Les réglages de session du cœur, envoyés avant la prochaine relecture. */
export function configureCoreSession(next: CoreSessionSettings): void {
  settings = { ...settings, ...next };
  settingsSent = false;
}

/**
 * Au démarrage de l'app, une fois la porte remise : les réglages, puis la session laissée par le lancement précédent.
 * `questionsWait` : une question posée d'ici là attend cette première relecture, au lieu d'un refus « pas de session ».
 */
export function startCoreSession(initial: CoreSessionSettings = {}, { questionsWait = false } = {}): Promise<SessionView | null> {
  started = true;
  configureCoreSession(initial);
  const first = restoreCoreSession();
  if (questionsWait && !isCatchingUp()) noteSessionCatchUp(first.then(() => undefined).finally(settleCatchUp));
  return first;
}

/** La langue de l'interface a changé : le cœur l'apprend, sans relire la session. */
export function setCoreLanguage(language: string): void {
  settings = { ...settings, language };
  if (!started) return;
  void whenCoreDoorSettled().then((door) => {
    if (door) void askCore(door, { domain: "session", type: "configure", serverUrl: null, language, requestTimeoutMs: null, offline: null });
  });
}

/** Relit la session quand tout ce que l'app a écrit est lisible, jusqu'à ce que plus rien n'arrive. */
async function catchUp(): Promise<void> {
  do {
    // Jeton, compte, adresse : le geste entier d'abord.
    await new Promise((resolve) => setTimeout(resolve, 0));
    while (landing.length > 0) await Promise.allSettled(landing.splice(0));
    await restoreCoreSession();
  } while (landing.length > 0);
}

/**
 * L'app a écrit `key` dans son stockage : si c'est une clé de session, et pas une écriture du cœur, il la relit.
 * `landed` : quand la plateforme l'aura prise, là où le cœur lit le stockage sans passer par le JavaScript (la TV).
 */
export function sessionKeyWritten(key: string, landed: PromiseLike<unknown> = Promise.resolve()): void {
  if (!started || coreWrites > 0 || !CORE_SESSION_KEYS.has(key)) return;
  landing.push(landed);
  if (!isCatchingUp()) noteSessionCatchUp(catchUp().finally(settleCatchUp));
}

/** La relecture attendue est faite ; l'app a pu écrire pendant la toute première. */
function settleCatchUp(): void {
  noteSessionCatchUp(landing.length > 0 ? catchUp().finally(settleCatchUp) : null);
}

/** Le stockage de l'app, tel que le cœur le voit : ce qu'IL écrit ne compte pas comme un changement de l'app. */
export function coreHostStorage(storage: HostStorage): HostStorage {
  const fromCore = <T>(write: () => T): T => {
    coreWrites++;
    try {
      return write();
    } finally {
      coreWrites--;
    }
  };
  return {
    getItem: (key) => storage.getItem(key),
    setItem: (key, value) => fromCore(() => storage.setItem(key, value)),
    removeItem: (key) => fromCore(() => storage.removeItem(key)),
  };
}

// Le compte a changé côté TypeScript (connexion, déconnexion, profil) : le cœur relit.
onUserChange(() => {
  // Une relecture attend déjà que les clés soient écrites : celle-ci lirait celles d'avant.
  if (started && coreWrites === 0 && !isCatchingUp()) void restoreCoreSession();
});

// Ce que le cœur dit de la session : la vue suit. Une session DIRECTE qu'il ferme est dite à l'app — il
// l'avait ouverte. Celle d'un serveur Tentacle appartient à l'app, qui a ses propres verdicts
// (`useAuthRefresh`) : deux 401 du cœur ne déconnectent personne.
// La route vers Jellyfin, elle, est tenue à part (`jellyfinRouteSync.ts`).
onCoreDoorReady((door) => {
  attachJellyfinRoute(door);
  door.subscribe((event) => {
    if (event.domain !== "session") return;
    if (event.type === "changed") setView(event.session);
    if (event.type === "expired" && view?.mode === "direct") notifyUserChange();
  });
});

export function getCoreSession(): SessionView | null {
  return view;
}

/** S'abonne aux changements de la vue de session ; rend de quoi se désabonner. */
export function subscribeCoreSession(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

/** La session vue par le cœur — mode (`direct` ou `server`), compte, fournisseurs ; `null` sans session ou sans cœur. */
export function useCoreSession(): SessionView | null {
  return useSyncExternalStore(subscribeCoreSession, getCoreSession, getCoreSession);
}

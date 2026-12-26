/**
 * LES GESTES DE SESSION — se connecter, se déconnecter, changer de serveur, ouvrir un profil : chacun
 * est une demande au moteur, qui écrit les clés et prévient. Aucune règle ici, aucune clé écrite.
 *
 * Au retour d'un geste, l'app est DÉJÀ au pas : la mémoire du stockage est relue (`followEngine`), et
 * `appSession` a dit à chacun ce qui a changé.
 */
import {
  askCore, onCoreDoorReady, provideDirectMark, directMarkWritten, startCoreSession, whenCoreDoorSettled,
} from "@tentacle-tv/api-client";
import type { AnswerOf, CoreDoor, CoreEvent, CoreResult, Intent } from "@tentacle-tv/core";
import type { UserRefresh } from "@tentacle-tv/core/generated/UserRefresh";
import type { SessionVerdict } from "@tentacle-tv/core/generated/SessionVerdict";
import type { PickedProfileDto } from "@tentacle-tv/shared";
import { EngineRefusal, SignInFailure } from "../auth/signInFailure";
import { setJellyfinTarget } from "../auth/entry/jellyfinTarget";
import { setSessionExpired } from "../auth/sessionState";
import { notifyStoredUserChange } from "../auth/storedUser";
import type { RNStorageAdapter } from "../storage/RNStorageAdapter";
import { DIRECT_SESSION_KEY, getAppSession, openAppSession, parseDirectMark, syncAppSession, type AppSession } from "./appSession";
import { requestProfilePicker } from "../family/profiles/pickerRequest";

let storage: RNStorageAdapter | null = null;
/** Pourquoi le serveur vient de refuser une connexion : dit par évènement, juste avant le refus. */
let refused: { status: number; body: unknown } | null = null;
const takeRefusal = (): typeof refused => {
  const last = refused;
  refused = null;
  return last;
};

/** Deux refus à cinq secondes d'écart, chacun borné par le délai du réseau (`session/validate.rs`). */
const VALIDATE_TIMEOUT_MS = 90_000;

/** Remet l'app au pas du moteur. */
function follow(engineMode?: AppSession["mode"]): void {
  storage?.followEngine();
  directMarkWritten();
  syncAppSession(engineMode === undefined ? undefined : { engineMode });
}

export async function askSession<I extends Intent>(intent: I, timeoutMs?: number): Promise<CoreResult<AnswerOf<I>>> {
  const door = await whenCoreDoorSettled();
  if (!door) return { ok: false, code: "no_core" };
  const answer = await askCore(door, intent, timeoutMs);
  follow();
  return answer;
}

function heard(event: CoreEvent): void {
  if (event.domain !== "session") return;
  switch (event.type) {
    case "changed":
      follow(event.session?.mode ?? null);
      // Le nom, les droits, la photo : ceux qui affichent le compte le relisent.
      notifyStoredUserChange();
      break;
    case "expired":
      // Fin confirmée par le serveur : l'écran de connexion dira pourquoi on y est.
      setSessionExpired(true);
      returnToJellyfin();
      break;
    case "loginRefused":
      refused = { status: event.status, body: event.refusal };
      break;
    case "profileEnded":
      requestProfilePicker("ended");
      break;
  }
}

/** Une fois le stockage relu : la session d'avant s'ouvre aussitôt, sans attendre le moteur — ni en dépendre. */
export function openSession(appStorage: RNStorageAdapter): void {
  storage = appStorage;
  openAppSession(appStorage);
  provideDirectMark(() => parseDirectMark(appStorage.getItem(DIRECT_SESSION_KEY)) !== null);
}

/** La porte remise : le moteur relit cette session et la tient. `language` : celle de l'interface, pour ses requêtes. */
export function followEngineSession(language: string): void {
  onCoreDoorReady((door: CoreDoor) => void door.subscribe(heard));
  void startCoreSession({ language });
}

/** L'adresse du serveur Tentacle choisi, gardée avant toute connexion. */
export function chooseServer(serverUrl: string) {
  // « Votre session a expiré » valait pour le serveur d'avant.
  if (serverUrl !== getAppSession().serverUrl) setSessionExpired(false);
  return askSession({ domain: "session", type: "setServer", serverUrl });
}

/**
 * Se connecter par le serveur Tentacle choisi. Rejette par une cause que `signInProblem` sait dire :
 * `SignInFailure` quand le serveur a refusé (compte désactivé, trop d'appareils…), `EngineRefusal` sinon.
 */
export async function signInToServer(username: string, password: string): Promise<void> {
  takeRefusal();
  const answer = await askSession({ domain: "session", type: "loginServer", serverUrl: null, username, password });
  if (answer.ok) return;
  const refusal = takeRefusal();
  throw refusal ? new SignInFailure(refusal.status, refusal.body) : new EngineRefusal(answer.code);
}

/** Une session directe se ferme : la connexion qui suit est celle de CE Jellyfin, jamais le choix d'un serveur. */
function returnToJellyfin(): void {
  const { mode, jellyfinUrl } = getAppSession();
  if (mode === "direct" && jellyfinUrl) setJellyfinTarget({ baseUrl: jellyfinUrl, name: null, version: null });
}

/** Se déconnecter : le serveur est prévenu s'il doit l'être, tout est effacé ici quoi qu'il réponde. */
export function signOut() {
  returnToJellyfin();
  return askSession({ domain: "session", type: "logout" });
}

/**
 * Quitter ce serveur pour un autre : session fermée, adresse et identité adoptée oubliées. En direct, le compte se
 * déconnecte d'abord — son jeton meurt chez Jellyfin et quitte le coffre : rien n'y resterait sans qu'on le voie.
 */
export async function leaveServer() {
  // Le but d'une connexion directe réussie est encore là : l'oublier, sinon l'app y ramènerait.
  setJellyfinTarget(null);
  // « Votre session a expiré » valait pour le serveur quitté : le suivant n'en sait rien.
  setSessionExpired(false);
  if (getAppSession().mode === "direct") await askSession({ domain: "session", type: "logout" });
  return askSession({ domain: "session", type: "changeServer" });
}

/** « Vider le cache », compte supprimé : la session, les comptes de l'appareil et tous les réglages. */
export async function forgetEverything(): Promise<void> {
  await leaveServer();
  await askSession({ domain: "accounts", type: "directForgetAll" });
  storage?.clear();
  syncAppSession();
}

/** La réponse du serveur au choix d'un profil devient la session. `null` : le moteur n'a pas pu. */
export async function openProfile(picked: PickedProfileDto): Promise<boolean | null> {
  const answer = await askSession({ domain: "session", type: "openProfile", picked });
  return answer.ok ? answer.data : null;
}

/** La session d'un profil rend la place au compte de l'appareil, sans le serveur. Faux : pas de profil, ou rien à reprendre. */
export async function backToAccount(): Promise<boolean> {
  const answer = await askSession({ domain: "family", type: "profileFallback" });
  return answer.ok && answer.data;
}

/** Relit le compte chez Jellyfin : nom, droits, photo. `null` : hors ligne ou refusé, rien n'a bougé. */
export async function refreshAccount(): Promise<UserRefresh | null> {
  const answer = await askSession({ domain: "session", type: "refreshUser" });
  return answer.ok ? answer.data : null;
}

/** La photo du compte ouvert, dite par « Qui regarde ? ». Vrai si elle a changé. */
export async function setAccountPhoto(imageTag: string | null): Promise<boolean> {
  const answer = await askSession({ domain: "session", type: "setPhoto", imageTag });
  return answer.ok && answer.data;
}

/**
 * La session vit-elle encore ? Le moteur demande au serveur, se reconnecte par les identifiants gardés
 * s'il le peut, et ne ferme que sur deux refus. `throttled` : au retour sur l'app, une fois par minute.
 */
export async function checkSession(throttled: boolean): Promise<SessionVerdict | "no_core"> {
  const answer = await askSession({ domain: "session", type: "validate", throttled }, VALIDATE_TIMEOUT_MS);
  return answer.ok ? answer.data : answer.code === "no_core" ? "no_core" : "unreachable";
}

/** L'app passe derrière, ou revient devant : le moteur se tait, puis reprend. */
export async function setAppActive(active: boolean): Promise<void> {
  if (active && (await storage?.readMissingSecrets())) {
    // Le jeton était sous clé au lancement (téléphone verrouillé) : la session s'ouvre maintenant.
    syncAppSession();
    await startCoreSession();
  }
  await askSession({ domain: "session", type: "appActive", active });
}

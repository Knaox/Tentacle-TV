/**
 * La CONNEXION DIRECTE — se brancher à un Jellyfin sans serveur Tentacle, avec
 * le jeton de l'UTILISATEUR. Tout se passe dans le cœur (`session`) : ici, les
 * gestes qu'un écran de connexion appelle, sans une ligne d'interface.
 *
 * - `findJellyfinServer` : l'adresse saisie est-elle un Jellyfin ?
 * - `loginDirect` : nom et mot de passe du compte ;
 * - `startQuickConnect` : un code à approuver depuis un appareil déjà connecté
 *   (la TV se connecte ainsi, sans clavier) ;
 * - `logoutCore` : fermer la session du cœur ;
 * - `validateCoreSession` : la session vit-elle encore ? (le cœur la ferme s'il
 *   est CONFIRMÉ qu'elle est morte, et l'efface du stockage).
 *
 * C'est le cœur qui écrit la session dans le stockage de l'app, sous les clés
 * d'aujourd'hui (`tentacle_token`, `tentacle_user`) plus la marque du direct
 * (`tentacle_direct_session`) : l'app la relit comme toute autre session. Le
 * mot de passe ne fait que passer ; le jeton ne revient jamais par ici.
 *
 * Un refus est un CODE (`invalid_credentials`, `quick_connect_disabled`,
 * `unreachable`…), jamais un message : l'écran le traduit. Sans cœur dans ce
 * binaire : `no_core`.
 */
import type { CoreDoor, CoreResult } from "@tentacle-tv/core";
import type { QuickConnectState } from "@tentacle-tv/core/generated/QuickConnectState";
import type { SessionVerdict } from "@tentacle-tv/core/generated/SessionVerdict";
import type { SessionView } from "@tentacle-tv/core/generated/SessionView";
import { askCore } from "./askCore";
import { whenCoreDoorSettled } from "./coreDoorStore";

const NO_CORE = { ok: false, code: "no_core" } as const;

/** Ce que Jellyfin dit de lui à cette adresse. */
export interface JellyfinServerFound {
  baseUrl: string;
  serverName: string | null;
  version: string | null;
}

/** L'adresse est-elle celle d'un Jellyfin qui répond ? `not_jellyfin` : quelque chose répond, sans identité de Jellyfin. */
export async function findJellyfinServer(baseUrl: string): Promise<CoreResult<JellyfinServerFound>> {
  const door = await whenCoreDoorSettled();
  if (!door) return NO_CORE;
  const info = await askCore(door, { domain: "session", type: "serverInfo", baseUrl });
  if (!info.ok) return info;
  // Sans identifiant, ce n'est pas (encore) un Jellyfin : son serveur d'attente rend un 200 sans `Id`.
  if (!info.data.ready) return { ok: false, code: "not_jellyfin" };
  return { ok: true, data: { baseUrl, serverName: info.data.serverName, version: info.data.version } };
}

/** Ouvre une session directe par le nom et le mot de passe du compte. */
export async function loginDirect(baseUrl: string, username: string, password: string): Promise<CoreResult<SessionView>> {
  const door = await whenCoreDoorSettled();
  if (!door) return NO_CORE;
  return askCore(door, { domain: "session", type: "loginDirect", baseUrl, username, password });
}

/** Ferme la session du cœur (directe ou non) : il efface le jeton et le compte du stockage. */
export async function logoutCore(): Promise<CoreResult<null>> {
  const door = await whenCoreDoorSettled();
  if (!door) return NO_CORE;
  return askCore(door, { domain: "session", type: "logout" });
}

/**
 * Demande au cœur si la session vit encore — en direct, `GET /Users/Me` avec le jeton du compte, deux refus à
 * cinq secondes d'écart avant de conclure. `expired` : il vient de la fermer et de l'effacer du stockage ;
 * tout autre verdict (panne, vérification récente) la garde. `throttled` : au retour sur l'app, une par minute au plus.
 */
export async function validateCoreSession(throttled: boolean): Promise<SessionVerdict | "no_core"> {
  const door = await whenCoreDoorSettled();
  if (!door) return "no_core";
  // Deux essais espacés de 5 s, chacun borné par le délai du réseau : plus long que le délai ordinaire de la porte.
  const answer = await askCore(door, { domain: "session", type: "validate", throttled }, 90_000);
  return answer.ok ? answer.data : "unreachable";
}

/** Une tentative Quick Connect en cours. */
export interface QuickConnectAttempt {
  /** Le code à afficher. */
  code: string;
  /** Comment elle finit : approuvée (la session est alors ouverte), expirée, ou en échec. */
  outcome: Promise<QuickConnectState>;
  /** L'abandonner (l'écran se ferme). */
  cancel(): void;
}

function watchOutcome(door: CoreDoor): { outcome: Promise<QuickConnectState>; stop(): void } {
  let stop = (): void => {};
  const outcome = new Promise<QuickConnectState>((resolve) => {
    stop = door.subscribe((event) => {
      if (event.domain !== "session" || event.type !== "quickConnect") return;
      stop();
      resolve(event.state);
    });
  });
  return { outcome, stop };
}

/** Demande un code Quick Connect à ce Jellyfin ; refus `quick_connect_disabled` s'il ne l'autorise pas. */
export async function startQuickConnect(baseUrl: string): Promise<CoreResult<QuickConnectAttempt>> {
  const door = await whenCoreDoorSettled();
  if (!door) return NO_CORE;
  // À l'écoute AVANT de demander : l'issue ne peut pas passer entre les deux.
  const { outcome, stop } = watchOutcome(door);
  const started = await askCore(door, { domain: "session", type: "quickConnectStart", baseUrl });
  if (!started.ok) {
    stop();
    return started;
  }
  return {
    ok: true,
    data: {
      code: started.data.code,
      outcome,
      cancel: () => {
        stop();
        void askCore(door, { domain: "session", type: "quickConnectCancel" });
      },
    },
  };
}

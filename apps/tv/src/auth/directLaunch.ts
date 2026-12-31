import { getCoreSession, restoreCoreSession } from "@tentacle-tv/api-client";
import { directDeviceMode, directOpeningStep } from "@tentacle-tv/tv-core";
import type { WhoBoard } from "@tentacle-tv/core/generated/WhoBoard";
import { askEngine } from "../core/askEngine";
import { forgetDirectAccount } from "./directAccounts";
import type { UnpairContext } from "./unpair";

/**
 * L'OUVERTURE d'une TV sans serveur Tentacle. La session du dernier compte est relue du stockage avant toute question : elle
 * n'a rien prouvé. Tant que le moteur n'a pas dit si elle se reprend, la TV reste sur « Qui regarde ? » et rien ne se
 * montre à son nom (S-02, docs/FAMILLE-DIRECT.md). Aucune règle ici : le moteur décide, tv-core dit où cela mène.
 */

/** Lire la mémoire de l'appareil et demander un visage à Jellyfin : plus long que l'ordinaire si le réseau est coupé. */
const OPENING_TIMEOUT_MS = 45_000;

export type DirectOpening =
  | { kind: "home" }
  | { kind: "picker"; board: WhoBoard }
  /** Plus aucun compte connecté : la connexion, au serveur du dernier s'il est connu. */
  | { kind: "signIn"; jellyfin: JellyfinToJoin | null }
  | { kind: "failed" };

export interface JellyfinToJoin {
  serverUrl: string;
  name: string | null;
  version: string | null;
  username?: string;
}

/** Les comptes de la TV, à choisir — ou la connexion s'il n'en reste aucun qui s'ouvre. */
export async function readDirectPicker(): Promise<DirectOpening> {
  const state = await askEngine({ domain: "accounts", type: "directState" });
  if (!state.ok) return { kind: "failed" };
  const { launch, reconnect, servers } = state.data;
  if (launch.kind === "signIn") {
    const server = reconnect ? servers.find((known) => known.serverUrl === reconnect.serverUrl) : undefined;
    return {
      kind: "signIn",
      jellyfin: reconnect && { serverUrl: reconnect.serverUrl, username: reconnect.name, name: server?.name ?? null, version: server?.version ?? null },
    };
  }
  const board = await askEngine({ domain: "family", type: "whoBoardAtLaunch" });
  return board.ok ? { kind: "picker", board: board.data } : { kind: "failed" };
}

/** La session relue au lancement s'est-elle reprise ? Une réponse par lancement ; ce qui agirait en son nom l'attend. */
let tellResumed: (resumed: boolean) => void = () => {};
const resumed = new Promise<boolean>((resolve) => { tellResumed = resolve; });
export const directSessionResumed = (): Promise<boolean> => resumed;

/** Le verdict de l'ouverture, une fois la session du lancement précédent relue par le moteur. */
export async function openDirectDevice(context: UnpairContext): Promise<DirectOpening> {
  await restoreCoreSession();
  const answer = await askEngine({ domain: "family", type: "whoOpening", wait: true, quiet: false }, OPENING_TIMEOUT_MS);
  const opening = answer.ok ? answer.data : null;
  const step = directOpeningStep(opening, getCoreSession() !== null && directDeviceMode(context.storage) === "session");
  if (step === "failed") return { kind: "failed" };
  // Le client de l'app parle déjà à ce Jellyfin (`initializeBackend`), et ses caches sont ceux de ce compte.
  if (step === "home") {
    tellResumed(true);
    return { kind: "home" };
  }
  tellResumed(false);
  if (opening?.leftSession) forgetDirectAccount(context);
  return opening?.board ? { kind: "picker", board: opening.board } : readDirectPicker();
}

/** Le Jellyfin où ajouter un compte : le dernier employé ici. */
export async function jellyfinToJoin(): Promise<JellyfinToJoin | null> {
  const state = await askEngine({ domain: "accounts", type: "directState" });
  const [last] = state.ok ? state.data.servers : [];
  return last ? { serverUrl: last.serverUrl, name: last.name, version: last.version } : null;
}

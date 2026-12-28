/**
 * Le hors ligne du mobile, tenu par le MOTEUR : c'est lui qui ouvre la base des titres gardés
 * (`Documents/offline/tentacle-offline.db`, celle des versions d'avant), qui décide des transferts, les mène avec
 * le natif, et qui purge. Ici, ce que l'app seule sait : où est la base, et qui écoute.
 *
 * ⚠️ Un seul maître : plus rien en JavaScript n'ouvre cette base. Deux SQLite dans le même processus ne
 * voient pas les verrous l'un de l'autre.
 */
import { onCoreDoorReady } from "@tentacle-tv/api-client";
import type { OfflineEvent } from "@tentacle-tv/core/generated/OfflineEvent";
import { i18n } from "@tentacle-tv/shared";
import { setExcludedFromBackup, startOfflineHost } from "../../modules/offline-storage";
import { publicLog } from "../../modules/offline-storage/publicLog";
import { isAppInFront } from "../core/appInFront";
import { getAppSession, onSessionChange } from "../session/appSession";
import { askOffline, askOfflineNow, setOfflineGate, tellOffline } from "./engine/askOffline";
import { prepareOfflineRoot } from "./engine/deviceFiles";
import { inOneGo } from "./engine/inOneGo";
import { loadSettings, refreshMirror } from "./engine/mirror";
import { runHevcRepair } from "./hevcRepair";
import { hostWords } from "./hostWords";
import { onEngineBusy, releaseScreen } from "./screenAwake";

export const DB_FILE_NAME = "tentacle-offline.db";

export type OfflineProgress = Omit<Extract<OfflineEvent, { type: "progress" }>, "type">;

const changedListeners = new Set<() => void>();
const progressListeners = new Set<(payload: OfflineProgress) => void>();
const playbackListeners = new Set<() => void>();

function subscribe<T>(listeners: Set<T>, listener: T): () => void {
  listeners.add(listener);
  return () => void listeners.delete(listener);
}

/** « Quelque chose a changé » : la liste est déjà relue quand l'écouteur est prévenu. */
export const subscribeOfflineChanged = (listener: () => void): (() => void) => subscribe(changedListeners, listener);

/** Progression d'un transfert (déjà étranglée par le moteur). */
export const subscribeOfflineProgress = (listener: (payload: OfflineProgress) => void): (() => void) => subscribe(progressListeners, listener);

/** La progression LOCALE d'une lecture a changé : listes et états se relisent — jamais la source du lecteur. */
export const subscribeOfflinePlaybackChanged = (listener: () => void): (() => void) => subscribe(playbackListeners, listener);

const tellAll = (listeners: Set<() => void>): void => {
  for (const listener of [...listeners]) listener();
};

async function onChanged(): Promise<void> {
  await refreshMirror();
  tellAll(changedListeners);
}

function hear(event: OfflineEvent, someChanged: () => void): void {
  switch (event.type) {
    case "progress":
      for (const listener of [...progressListeners]) listener(event);
      return;
    case "changed":
      return someChanged();
    case "playbackChanged":
      void refreshMirror().then(() => tellAll(playbackListeners));
      return;
    case "busy":
      return onEngineBusy(event.busy);
    case "unexpected":
      return publicLog("transferts", `imprévu : ${event.context}`, "warn");
  }
}

let opened: Promise<boolean> | null = null;

/** Ouvre la base au nom de l'appareil. Personne n'est connecté, ou elle ne répond pas : faux, et on réessaiera. */
async function open(): Promise<boolean> {
  if (getAppSession().mode === null) return false;
  try {
    const root = prepareOfflineRoot();
    // Un rechargement du JavaScript retrouve le moteur ouvert, ses transferts en route : rien ne se coupe.
    const status = await askOfflineNow({ domain: "offline", type: "engineOpen", dbPath: `${root}/${DB_FILE_NAME}`, mediaRoot: root });
    const { found, saved, climbDeferred, rebuilt } = status.opening;
    if (saved || climbDeferred || rebuilt) publicLog("hors-ligne-fond", `base ouverte : palier ${found}, copie ${saved}, montée remise ${climbDeferred}, refaite ${rebuilt}`);
    return true;
  } catch (error) {
    publicLog("hors-ligne-fond", `la base ne s'ouvre pas (${error instanceof Error ? error.message : "inconnu"})`, "warn");
    return false;
  }
}

/** La base est ouverte. Une seule ouverture à la fois ; un échec se retente à la demande suivante. */
function whenOpen(): Promise<boolean> {
  opened ??= open().then((ok) => {
    if (!ok) opened = null;
    return ok;
  });
  return opened;
}

let ready: Promise<void> | null = null;

/** La base est ouverte, ses réglages et sa liste sont lus — ou elle ne s'ouvre pas, et il n'y a rien à montrer. */
export function whenOfflineReady(): Promise<void> {
  ready ??= start().then((ok) => {
    if (!ok) ready = null;
  });
  return ready;
}

/**
 * Le moteur vient de reprendre la session. Au lancement, l'ouverture part avant lui : elle est refusée (`no_session`), et le compte
 * n'ayant pas changé pour l'app, rien d'autre ne la retente. Un serveur muet laissait alors les titres gardés illisibles.
 */
async function openOnceSessionHeld(): Promise<void> {
  // Une ouverture en route a pu partir trop tôt, elle aussi : son sort d'abord.
  await ready;
  if (opened === null) await whenOfflineReady();
}

async function start(): Promise<boolean> {
  if (!(await whenOpen())) return false;
  await loadSettings().catch(() => undefined);
  await onChanged();
  // Le disque est toujours là, même hors ligne : l'espace se recale, les restes d'un arrêt s'effacent.
  tellOffline({ domain: "offline", type: "repairUsage", removeOrphans: true });
  runHevcRepair();
  return true;
}

/** Le natif écoute le moteur, avec les mots de sa notification. Redit quand la langue change. */
const listenNatively = (): void => void startOfflineHost(hostWords());

/** Suit le moteur et ouvre la base dès qu'une session existe. Une fois par lancement (`core/coreBoot.ts`). */
export function followEngineOffline(): void {
  setOfflineGate(whenOpen);
  onCoreDoorReady((door) => {
    const root = prepareOfflineRoot();
    // AVANT l'ouverture : ses premières demandes ont un pilote, et le réseau du téléphone est connu.
    listenNatively();
    i18n.on("languageChanged", listenNatively);
    // Annoncé titre par titre, relu une fois pour tous.
    const someChanged = inOneGo(() => {
      // Une fin de transfert en est un : certaines opérations du système remettent cet attribut à zéro.
      setExcludedFromBackup(root, true);
      return onChanged();
    }, isAppInFront);
    door.subscribe((event) => {
      if (event.domain === "offline") hear(event, someChanged);
      else if (event.domain === "session" && event.type === "changed" && event.session) void openOnceSessionHeld();
    });
    void whenOfflineReady();
  });
  onSessionChange(({ identity }) => {
    if (!identity) return;
    // Un autre compte, un profil, plus personne : à qui appartient ce qui se montre se relit au moteur.
    if (opened === null) void whenOfflineReady();
    else followAccount();
  });
}

function followAccount(): void {
  void askOffline({ domain: "offline", type: "engineRefreshProvider" })
    .catch(() => undefined)
    .then(onChanged);
}

/** Déconnexion, vidage du cache : l'écran n'est plus tenu allumé. */
export const stopOfflineRuntime = releaseScreen;

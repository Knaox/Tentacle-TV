/**
 * La PORTE ÉTROITE du cœur, vue d'un client — trois fonctions, rien d'autre :
 * démarrer, envoyer une intention et recevoir sa réponse, s'abonner aux
 * évènements.
 *
 * Un HABIT (`CoreHabit`) porte ces trois fonctions sur une plateforme : le
 * module natif de React Native (mobile, TV), WebAssembly dans Node (tests). Il ne fait passer que du texte JSON
 * et ne change pas quand une fonction s'ajoute au cœur. `createCoreDoor` en
 * fait la porte typée que lisent les crochets : les types des messages sont
 * GÉNÉRÉS depuis le Rust (`./generated`).
 *
 * La porte sert aussi les SERVICES DE LA PLATEFORME (`./hostServices`) : le
 * cœur les demande par un évènement `host`, elle y répond par une intention.
 * Ces messages portent des jetons — ils ne sont JAMAIS remis aux écouteurs.
 */
import type { Event } from "./generated/Event";
import type { HostIntent } from "./generated/HostIntent";
import { answerHostRequest, type HostServices } from "./hostServices";
import type { Intent } from "./generated/Intent";
import type { Reply } from "./generated/Reply";
import type { StartConfig } from "./generated/StartConfig";

/** Ce qu'une plateforme doit fournir : les trois fonctions, en texte JSON. */
export interface CoreHabit {
  /** 0 : démarré (ou déjà là) ; sinon le code de l'échec. */
  start(configJson: string): Promise<number>;
  /** Rend TOUJOURS une réponse : un refus n'est pas une erreur. */
  dispatch(intentJson: string): Promise<string>;
  /** Abonne l'unique écouteur de la porte, pour la vie du processus. */
  subscribe(listener: (eventJson: string) => void): void;
}

/** Un évènement du cœur tel qu'une app le reçoit : tout, sauf les demandes faites à la plateforme. */
export type CoreEvent = Exclude<Event, { domain: "host" }>;

/** Pourquoi le cœur n'a pas démarré — les codes de `tentacle_core_start`. */
export type CoreStartFailure = "invalid_config" | "storage" | "thread" | "unknown";

const START_FAILURES: Record<number, CoreStartFailure> = { 1: "invalid_config", 2: "storage", 3: "thread" };

export type CoreStartResult = { started: true } | { started: false; failure: CoreStartFailure };

export interface CoreDoor {
  /** Démarre le cœur une fois ; les appels suivants rendent le même résultat. Un échec s'oublie : le suivant réessaie. */
  start(config?: Partial<StartConfig>): Promise<CoreStartResult>;
  dispatch(intent: Intent): Promise<Reply>;
  /** Rend la fonction qui désabonne. */
  subscribe(listener: (event: CoreEvent) => void): () => void;
}

const REFUSED_UNREADABLE: Reply = { status: "refused", code: "unreadable_reply" };

/** Ce que le cœur répond à l'intention `I` : la réponse du MÊME domaine et du même type. */
export type AnswerOf<I extends Intent> =
  Extract<Reply, { status: "ok"; domain: I["domain"]; type: I["type"] }> extends { data: infer Data } ? Data : null;

/** Une réponse du cœur, prête à lire : ses données, ou le code de son refus. */
export type CoreResult<Data> = { ok: true; data: Data } | { ok: false; code: string };

/**
 * Pose une question au cœur et rend la réponse TYPÉE d'après l'intention —
 * c'est par ici que les crochets interrogent le cœur.
 */
export async function ask<I extends Intent>(door: CoreDoor, intent: I): Promise<CoreResult<AnswerOf<I>>> {
  const reply = await door.dispatch(intent);
  if (reply.status === "refused") return { ok: false, code: reply.code };
  // La réponse porte le domaine et le type de son intention : le cœur le garantit.
  if (reply.domain !== intent.domain || reply.type !== intent.type) return { ok: false, code: "mismatched_reply" };
  // Une réponse sans rien à dire (variante sans charge côté Rust) n'a pas de champ `data` : elle vaut `null`.
  return { ok: true, data: ("data" in reply ? reply.data : null) as AnswerOf<I> };
}

/**
 * @param services ce que la plateforme prête au cœur (stockage de l'app,
 *   coffre, identité de l'appareil). Sans eux, le cœur s'entend répondre
 *   « pas de ce service » : ses règles pures marchent, pas ses sessions.
 */
export function createCoreDoor(habit: CoreHabit, services?: HostServices): CoreDoor {
  const listeners = new Set<(event: CoreEvent) => void>();
  let starting: Promise<CoreStartResult> | null = null;

  const forward = (eventJson: string): void => {
    let event: Event;
    try {
      event = JSON.parse(eventJson) as Event;
    } catch {
      return;
    }
    if (event.domain === "host") {
      // Une demande à la plateforme : on y répond, personne d'autre ne la voit.
      const { id, request } = event;
      void answerHostRequest(services, request).then((result) => {
        const response: { domain: "host" } & HostIntent = { domain: "host", type: "response", id, result };
        return habit.dispatch(JSON.stringify(response));
      });
      return;
    }
    // Copie : un écouteur peut se désabonner pendant qu'on le prévient.
    for (const listener of [...listeners]) listener(event);
  };

  return {
    start(config = {}) {
      starting ??= habit.start(JSON.stringify(config)).then((code): CoreStartResult => {
        if (code !== 0) {
          starting = null;
          return { started: false, failure: START_FAILURES[code] ?? "unknown" };
        }
        // Un seul abonnement à l'habit : la porte répartit aux écouteurs.
        habit.subscribe(forward);
        return { started: true };
      });
      return starting;
    },
    async dispatch(intent) {
      const replyJson = await habit.dispatch(JSON.stringify(intent));
      try {
        return JSON.parse(replyJson) as Reply;
      } catch {
        return REFUSED_UNREADABLE;
      }
    },
    subscribe(listener) {
      listeners.add(listener);
      return () => {
        listeners.delete(listener);
      };
    },
  };
}

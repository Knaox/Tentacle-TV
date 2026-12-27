/**
 * Le suivi en direct des transferts : le moteur décide quoi montrer et quand le redessiner (`liveStep`) ; ici, la
 * surface du téléphone — une Live Activity ou la notification d'Android —, et ce que le système en fait.
 *
 * Singleton de module, hors React : il suit le moteur même quand aucun écran ne rend. Démarré par `OfflineLiveActivity`
 * (le compte de l'appareil), arrêté à la déconnexion. Un pas à la fois : le suivant attend la réponse du moteur.
 */
import { AppState, type AppStateStatus } from "react-native";
import { i18n } from "@tentacle-tv/shared";
import type { OfflineLiveContent } from "@tentacle-tv/core/generated/OfflineLiveContent";
import type { OfflineLiveStep } from "@tentacle-tv/core/generated/OfflineLiveStep";
import { isLiveTransfers, subscribeDeviceSettings } from "../deviceSettings";
import { askOffline } from "../engine/askOffline";
import { listOfflineEntries } from "../engineApi";
import { subscribeOfflineChanged, subscribeOfflineProgress } from "../engineRuntime";
import { entryTitle } from "../entryTitle";
import { liveTexts } from "./liveText";
import { platformLiveSurface, type LiveSurface } from "./liveSurface";
import { RELEASE_DELAY_MS, redrawOnMove, retryNow, wantsMoreTime, type LiveSurfaceOutcome } from "./liveSurfaceRepair";

let surface: LiveSurface = platformLiveSurface();
let userId: string | null = null;
/** Une session de PROFIL est ouverte : le lot du compte continue en coulisse, et ne se montre pas. */
let hidden = false;
let shown: OfflineLiveContent | null = null;
/** Le texte d'état affiché : sur Android, « Prêt dans 12 min » se réécrit quand la minute change. */
let shownStatus: string | null = null;
let outcome: LiveSurfaceOutcome = "pending";
let lastDrawMs = 0;
/** Seul le verdict du DERNIER dessin compte : un plus ancien qui répond tard est ignoré. */
let drawing = 0;
let timeHeld = false;
let unsubscribers: Array<() => void> = [];

const translate = (key: string, params?: Record<string, unknown>): string => String(i18n.t(key, params));

function titleOf(itemId: string): string | null {
  const entry = userId === null ? undefined : listOfflineEntries(userId).find((candidate) => candidate.itemId === itemId);
  return entry ? entryTitle(entry) : null;
}

const textsOf = (content: OfflineLiveContent, nowMs: number) => liveTexts(content, nowMs, translate, titleOf);

function draw(content: OfflineLiveContent, nowMs: number): void {
  const texts = textsOf(content, nowMs);
  shown = content;
  shownStatus = texts.status;
  lastDrawMs = nowMs;
  outcome = "pending";
  const mine = ++drawing;
  void surface.show(content, texts, translate("offline:transferNotifChannel")).then((result) => {
    if (mine === drawing) outcome = result;
  });
}

function erase(): void {
  if (shown !== null) surface.end();
  shown = null;
  shownStatus = null;
  outcome = "pending";
  drawing += 1;
}

function apply(step: OfflineLiveStep, nowMs: number): void {
  if (step.kind === "end") return erase();
  if (step.kind === "draw") return draw(step.content, nowMs);
  // Rien de neuf pour le moteur : un refus se retente, et la minute écrite en toutes lettres a pu changer.
  if (step.content === null || shown === null) return;
  const stale = step.content.phase === "transferring" && textsOf(step.content, nowMs).status !== shownStatus;
  if (stale || retryNow(AppState.currentState, outcome, nowMs - lastDrawMs)) draw(step.content, nowMs);
}

let stepping: Promise<void> | null = null;
let again: { force: boolean } | null = null;

/** Un pas : le moteur dit quoi dessiner. Demandé pendant un pas, un seul autre suit. */
export function recomputeLive(force = false): Promise<void> {
  if (stepping !== null) {
    again = { force: force || (again?.force ?? false) };
    return stepping;
  }
  const run = async (): Promise<void> => {
    let next: { force: boolean } | null = { force };
    while (next !== null) {
      again = null;
      if (userId === null || !surface.available()) erase();
      else {
        const step = await askOffline({ domain: "offline", type: "liveStep", shown: !hidden && isLiveTransfers(), force: next.force }).catch(() => null);
        if (step !== null && userId !== null) apply(step, Date.now());
      }
      syncTime(AppState.currentState);
      next = again;
    }
  };
  stepping = run().finally(() => {
    stepping = null;
  });
  return stepping;
}

/** Derrière, quelques secondes de plus tant que rien n'est mesuré ; rendues dès qu'un temps restant est publié. */
function syncTime(place: AppStateStatus | null | undefined): void {
  const wants = userId !== null && wantsMoreTime(place, shown?.phase ?? null);
  if (wants === timeHeld) return;
  timeHeld = wants;
  if (wants) return surface.holdTime();
  const held = surface;
  setTimeout(() => {
    if (!timeHeld) held.releaseTime();
  }, RELEASE_DELAY_MS);
}

function followAppState(): () => void {
  const subscription = AppState.addEventListener("change", (place) => {
    // Le délai se prend TOUT DE SUITE : iOS n'attend pas la réponse du moteur pour nous endormir.
    syncTime(place);
    if (redrawOnMove(place, shown !== null, outcome)) void recomputeLive(true);
  });
  return () => subscription.remove();
}

/** Démarre le suivi pour ce compte ; une activité orpheline d'un lancement d'avant est effacée. */
export function startLiveTransfers(nextUserId: string): () => void {
  stopLiveTransfers();
  userId = nextUserId;
  const redo = (): void => void recomputeLive();
  unsubscribers = [subscribeOfflineChanged(redo), subscribeOfflineProgress(redo), subscribeDeviceSettings(redo), followAppState()];
  void recomputeLive(true).then(() => {
    // Rien à suivre : l'activité laissée par un lancement d'avant (l'app tuée en plein transfert) s'en va.
    if (shown === null) surface.end();
  });
  return stopLiveTransfers;
}

export function stopLiveTransfers(): void {
  for (const unsubscribe of unsubscribers) unsubscribe();
  unsubscribers = [];
  erase();
  userId = null;
  syncTime(AppState.currentState);
}

/** Session de profil ouverte (`true`) ou retour sur le compte : voir `hidden`. */
export function setLiveHidden(next: boolean): void {
  if (hidden === next) return;
  hidden = next;
  void recomputeLive(true);
}

/** Essais seulement : une surface factice. */
export function setLiveSurfaceForTests(next: LiveSurface): void {
  surface = next;
}

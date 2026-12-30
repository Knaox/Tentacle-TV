import type { MediaItem, PlayerOverlay, ResolvedSegment } from "@tentacle-tv/shared";
import { playerOpened, type ScrubCountdownState } from "@tentacle-tv/tv-core";
import {
  endKicker, episodeLine, nextCountdownLabel, scrubSay, skipPillLabel, upNextKicker, type EpisodeNumbers, type Translate,
} from "../../redesign/screens/player/playerLabels";
import type { Skin } from "../../redesign/skin/skin";
import type {
  EndScreenModel,
  FrameImage,
  PlayerMedia,
  PlayerPhase,
  SkipPillModel,
  StillWatchingModel,
  TimelineSegment,
  UpNextModel,
} from "../../redesign/screens/player/playerTypes";
import { plainText } from "./playerArt";
import { REMOTE_BINDINGS } from "../../platform/input";

/**
 * L'état du lecteur, projeté dans le contrat de l'habillage refondu
 * (`PlayerChromeView`). Des fonctions pures : rien n'y est lu ni décidé —
 * l'arbitre partagé tranche les surimpressions, les hooks du lecteur tiennent
 * l'état ; ici, on les TRADUIT.
 */

/** La saison et le numéro d'un épisode ; Jellyfin ne les connaît pas toujours. */
export const numbersOf = (item: MediaItem): EpisodeNumbers => ({ season: item.ParentIndexNumber, episode: item.IndexNumber });

/** Ce qu'on regarde : le film ; pour un épisode, sa série, et la ligne qui le nomme. */
export function buildPlayerMedia(item: MediaItem, backdropUri: string | undefined, t: Translate): PlayerMedia {
  const episode = item.Type === "Episode";
  return {
    title: (episode ? item.SeriesName : undefined) ?? item.Name ?? "",
    subtitle: episode ? episodeLine(t, numbersOf(item), item.Name) : undefined,
    backdropUri,
  };
}

/** L'ouverture : résolution du flux (jalon PrismCore), première image, lecture. */
export function buildPhase(args: {
  streamUrl: string | null;
  failed: boolean;
  hasStarted: boolean;
  videoError: string | null;
  step: { label: string } | null;
  t: Translate;
  /** L'échec dit qui manque quand c'est une panne (cf. usePlaybackRecovery). */
  failedMessage?: string | null;
  /** Une ouverture qui se fait attendre le dit (cf. useStartupWait). */
  startHint?: string | null;
  /** Les droits de lecture du compte refusent : le message, son aide, et Retour seul. */
  refused?: { message: string; hint: string } | null;
}): PlayerPhase {
  // Une erreur avant la première image n'enferme pas sous l'écran de
  // chargement : le bandeau la dit, par-dessus l'habillage (comme avant).
  const { failed, hasStarted } = args;
  if (playerOpened({ hasStream: !!args.streamUrl, hasStarted, hasError: !!args.videoError, failed })) return { kind: "playing" };
  // Échouée : jamais résolue, ou refusée par le lecteur avant la première image.
  if (!args.streamUrl || failed) {
    if (args.refused) return { kind: "failed", message: args.refused.message, refused: { hint: args.refused.hint } };
    if (!args.failed) return { kind: "resolving", step: args.step };
    return { kind: "failed", message: args.failedMessage ?? args.t("player:loadFailed") };
  }
  return { kind: "starting", hint: args.startHint ?? null };
}

/**
 * La pilule de saut, d'après l'arbitre partagé : un passage à sauter
 * (`skip`) ou la suite à rejoindre (`nextButton`). Le décompte se mesure sur
 * la durée RÉELLE du minuteur (`countdownTotals`), pas sur dix secondes.
 */
export function buildSkipPill(overlay: PlayerOverlay, t: Translate, skipTotalMs: number): SkipPillModel | null {
  if (overlay.kind === "nextButton") {
    return { kind: "next", label: skipPillLabel(t, "goToNextEpisode", null), countdown: null, refusable: false };
  }
  if (overlay.kind !== "skip") return null;
  const remaining = overlay.countdownSeconds;
  const action = overlay.action.kind;
  return {
    kind: action === "endOfPlayback" ? "end" : action === "nextEpisode" ? "next" : "segment",
    label: skipPillLabel(t, overlay.labelKey, remaining),
    countdown: remaining !== null ? { remaining, total: Math.max(remaining, skipTotalMs / 1000) } : null,
    // Le refus suit le caractère AUTOMATIQUE du passage, tant qu'il n'est pas
    // déjà en sourdine — même règle que le bouton actuel.
    refusable: overlay.auto && overlay.dismissible,
  };
}

/**
 * La carte « À suivre » du générique. Le décompte ne s'annonce que si la
 * suite part VRAIMENT toute seule : minuteur réglé mais lecture auto éteinte,
 * il irait au bout sans rien lancer — aucune échéance, une simple proposition.
 */
export function buildUpNext(args: {
  next: MediaItem;
  imageUri?: string;
  countdownSeconds: number | null;
  autoPlay: boolean;
  t: Translate;
}): UpNextModel {
  const { next, countdownSeconds, t } = args;
  return {
    imageUri: args.imageUri,
    kicker: upNextKicker(t, numbersOf(next)),
    title: next.Name ?? "",
    countdownLabel: args.autoPlay && countdownSeconds !== null ? nextCountdownLabel(t, countdownSeconds) : undefined,
  };
}

/**
 * La vraie fin d'un épisode : la même suite, dite en grand, et la note de celui
 * qu'on quitte. `film` : dans une soirée, on quitte aussi un film.
 */
export function buildEndScreen(
  upNext: UpNextModel, next: MediaItem, t: Translate, { film = false, ...extra }: { skin: Skin; rating: number | null | undefined; film?: boolean },
): EndScreenModel {
  return { ...upNext, kicker: endKicker(t, numbersOf(next)), overview: plainText(next.Overview), ask: t(film ? "player:tv.rateFilm" : "player:tv.rateEpisode"), ...extra };
}

/**
 * « Vous regardez encore ? » dit en mots : la question et son décompte (en
 * secondes arrondies au-dessus, jamais « 0 seconde » tant qu'elle est posée),
 * puis la pause. Rien en lecture.
 */
export function buildStillWatching(
  state: { phase: "none" | "asking" | "paused"; remainingMs: number; countdownMs: number },
  t: Translate,
): StillWatchingModel | null {
  if (state.phase === "none") return null;
  const asking = state.phase === "asking";
  return {
    phase: state.phase,
    title: t(asking ? "player:stillWatching.title" : "player:stillWatching.pausedTitle"),
    body: asking
      ? t("player:stillWatching.countdown", { count: Math.max(1, Math.ceil(state.remainingMs / 1000)) })
      : t("player:stillWatching.pausedBody"),
    remainingMs: state.remainingMs,
    totalMs: state.countdownMs,
    continueLabel: t("player:stillWatching.continue"),
    pauseLabel: t("player:stillWatching.pause"),
    resumeLabel: t("player:stillWatching.resume"),
  };
}

/** Ce qui va se passer pendant l'avance (tv-core `scrubCountdown`), sous l'heure visée. `origin` : d'où elle est partie. */
export function buildScrubSay(state: ScrubCountdownState | null, t: Translate, origin: number): string {
  return scrubSay(t, state, origin, REMOTE_BINDINGS.hints);
}

/**
 * Les passages que la barre marque, d'après les segments RÉSOLUS du serveur
 * (les mêmes que l'arbitre lit). Les publicités n'ont de surface nulle part —
 * aucun réglage, aucun bouton — : la barre les tait aussi.
 */
export function timelineSegments(segments: readonly ResolvedSegment[]): TimelineSegment[] {
  return segments
    .filter((segment) => segment.type !== "Commercial")
    .map((segment) => ({ start: segment.startMs / 1000, end: segment.endMs / 1000 }));
}

/** Une case de planche trickplay → l'image plein cadre de la vue. */
export function trickplayFrame(
  info: { Width: number; Height: number; TileWidth: number; TileHeight: number } | null | undefined,
  frame: { url: string; xInTile: number; yInTile: number } | null | undefined,
): FrameImage | null {
  if (!info || !frame) return null;
  return {
    uri: frame.url,
    crop: {
      x: frame.xInTile,
      y: frame.yInTile,
      width: info.Width,
      height: info.Height,
      sheetWidth: info.Width * info.TileWidth,
      sheetHeight: info.Height * info.TileHeight,
    },
  };
}

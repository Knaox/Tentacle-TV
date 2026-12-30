import type { SkipLabelKey } from "@tentacle-tv/shared";
import { BASE_REMOTE_HINTS, type RemoteHints, type ScrubCountdownOutcome } from "@tentacle-tv/tv-core";
import { formatClock } from "./formatClock";
import type { PlayerLabels } from "./playerTypes";

/**
 * Les mots de l'habillage, tirés des clés i18n (`player`, `common`) — le
 * seul endroit où la vue et ses clés se rencontrent. Purs : l'intégration
 * les appelle avec son `t`, le banc avec `i18n.t`.
 */

export type Translate = (key: string, options?: Record<string, unknown>) => string;

export function playerChromeLabels(t: Translate, seek: { back: number; forward: number }): PlayerLabels {
  return {
    back: t("common:back"),
    play: t("player:play"),
    pause: t("player:pause"),
    seekBack: t("player:seekBackBy", { seconds: seek.back }),
    seekForward: t("player:seekForwardBy", { seconds: seek.forward }),
    bar: t("player:tv.bar"),
    previous: t("player:previousEpisodeLabel"),
    next: t("player:nextEpisodeLabel"),
    episodes: t("player:episodes"),
    tracks: t("player:tracks"),
    dismiss: t("player:dismiss"),
    playNow: t("player:playNow"),
    opening: t("player:prismPreparing"),
    retry: t("player:retry"),
    audio: t("player:audio"),
    subtitles: t("player:subtitles"),
    quality: t("player:quality"),
    auto: t("player:qualityAutoBadge"),
    qualityNote: t("player:tv.qualityNote"),
    leaveEnd: t("player:tv.leaveEnd"),
    rateEpisode: t("player:tv.rateEpisode"),
    rate: t("player:tv.rate"),
  };
}

/** Un épisode, par ses numéros ; Jellyfin ne les connaît pas toujours. */
export interface EpisodeNumbers {
  season: number | null | undefined;
  episode: number | null | undefined;
}

const numbered = ({ season, episode }: EpisodeNumbers) => season != null && episode != null;

/** Au-dessus du titre de la série : « Saison 1, épisode 3 · Llamigos », ou le nom seul. */
export function episodeLine(t: Translate, numbers: EpisodeNumbers, name: string | undefined): string | undefined {
  const line = numbered(numbers) ? t("player:tv.episodeLine", { ...numbers }) : undefined;
  return [line, name].filter(Boolean).join(" · ") || undefined;
}

/** L'encart du générique : « À suivre · S1 · É3 ». */
export function upNextKicker(t: Translate, numbers: EpisodeNumbers): string {
  const upNext = t("player:tv.upNext");
  return numbered(numbers) ? `${upNext} · ${t("player:tv.episodeCode", { ...numbers })}` : upNext;
}

/** La fin d'un épisode : « À suivre, saison 1, épisode 3 ». */
export function endKicker(t: Translate, numbers: EpisodeNumbers): string {
  return numbered(numbers) ? t("player:tv.upNextLong", { ...numbers }) : t("player:tv.upNext");
}

/** Le libellé de la pilule : la forme décomptée quand un décompte court
 *  (« Passer l'intro dans 5 s »). « Aller à l'épisode suivant » n'en a pas. */
export function skipPillLabel(t: Translate, labelKey: SkipLabelKey, countdownSeconds: number | null): string {
  if (labelKey === "goToNextEpisode" || countdownSeconds === null) return t(`player:${labelKey}`);
  return t(`player:${labelKey}In`, { seconds: countdownSeconds });
}

/** Un saut, dit en un mot : « +30 s », « −10 s » (cumulés). */
export function seekFlashLabel(t: Translate, deltaSeconds: number): string {
  const seconds = Math.abs(Math.round(deltaSeconds));
  return t(deltaSeconds >= 0 ? "player:seekFlashForward" : "player:seekFlashBack", { seconds });
}

/**
 * Ce qui va se passer pendant l'avance, sous l'heure visée : « Lecture dans
 * 5 s · OK : lire ici », ou « Retour à 12:34 dans 5 s · OK : lire ici » selon
 * le réglage « Avance rapide ». Sans décompte (un maintien, une avance ouverte
 * en pause) : le geste seul. `hints` : les mots qui nomment les touches
 * (`RemoteBindings.hints`) ; le banc garde ceux de la Siri Remote.
 */
export function scrubSay(
  t: Translate, countdown: { outcome: ScrubCountdownOutcome; remaining: number } | null, origin: number,
  hints: RemoteHints = BASE_REMOTE_HINTS,
): string {
  const here = t(hints.scrubPlayHere);
  if (!countdown) return here;
  const seconds = countdown.remaining;
  const what = countdown.outcome === "return"
    ? t("player:scrubReturnToIn", { time: formatClock(origin), seconds })
    : t("player:scrubPlayIn", { seconds });
  return `${what} · ${here}`;
}

/** « Lire maintenant dans 8 s » — le geste de « À suivre » et de la fin d'un épisode, quand il part tout seul. */
export function nextCountdownLabel(t: Translate, seconds: number): string {
  return t("player:playNowIn", { seconds });
}

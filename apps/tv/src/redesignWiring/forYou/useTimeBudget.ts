import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { useIsFocused } from "@react-navigation/native";
import { useJellyfinClient, useTentacleConfig } from "@tentacle-tv/api-client";
import type { MediaItem } from "@tentacle-tv/shared";
import {
  stepperNext, TIME_BUDGET_NEAR_END, TIME_BUDGET_STOPS, TIME_BUDGET_STORAGE_KEY, timeBudgetEnd, timeBudgetEndless, timeBudgetFits, timeBudgetKept,
  timeBudgetShare, timeBudgetText,
} from "@tentacle-tv/tv-core";
import type { FocusStore } from "../../platform/tvos/focus/focusStore";
import { useStepper } from "../../platform/tvos/focus/useStepper";
import { TIME_SECTION_KEY, TIME_SLIDER_KEY, type TimeBudgetModel } from "../../redesign/screens/forYou/TimeBudget";
import { posterUriOf } from "../cards/cardArtwork";
import { cardTitleOf } from "../cards/cardModels";
import { imagePixels } from "../cards/imagePixels";
import { useTimePicks } from "./useTimeSources";

/** La hauteur d'une petite affiche, à l'échelle de l'écran. */
const POSTER_HEIGHT = imagePixels(186);
/** Le temps choisi s'écrit une fois la main posée, pas à chaque cran. */
const KEEP_AFTER_MS = 500;
const MINUTE = 60_000;

/** L'heure, à la minute, tant que la page est devant. */
function useMinuteOfDay(active: boolean): number {
  const read = () => {
    const now = new Date();
    return now.getHours() * 60 + now.getMinutes();
  };
  const [minute, setMinute] = useState(read);
  useEffect(() => {
    if (!active) return undefined;
    let timer: ReturnType<typeof setTimeout>;
    const wait = () => {
      setMinute(read());
      timer = setTimeout(wait, MINUTE - (Date.now() % MINUTE) + 50);
    };
    wait();
    return () => clearTimeout(timer);
  }, [active]);
  return minute;
}

/**
 * « Combien de temps avez-vous ? », côté données : le temps choisi — gardé sur
 * l'appareil, sous la clé du bureau et du mobile —, les titres qui tiennent dedans
 * et l'heure où l'on aurait fini. GAUCHE et DROITE le règlent quand la glissière a
 * le focus (`useStepper`). `null` : aucun titre à proposer, la section ne se
 * montre pas.
 */
export interface TimeBudgetState {
  model: TimeBudgetModel | null;
  itemAt: (index: number) => MediaItem | undefined;
}

export function useTimeBudget(focus: FocusStore, suggested: readonly MediaItem[]): TimeBudgetState {
  const { t } = useTranslation("mueDiscover");
  const client = useJellyfinClient();
  const { storage } = useTentacleConfig();
  const front = useIsFocused();
  const [stop, setStop] = useState(() => timeBudgetKept(storage.getItem(TIME_BUDGET_STORAGE_KEY)));
  const minutes = TIME_BUDGET_STOPS[stop];
  // Une fois demandés, les films fleuves restent : la main qui revient ne les fait pas disparaître.
  const [long, setLong] = useState(minutes >= TIME_BUDGET_NEAR_END);
  if (!long && minutes >= TIME_BUDGET_NEAR_END) setLong(true);
  useStepper(focus, {
    focusKey: TIME_SLIDER_KEY,
    sectionKey: TIME_SECTION_KEY,
    enabled: front,
    onStep: useCallback((by) => setStop((at) => stepperNext(at, by, TIME_BUDGET_STOPS.length)), []),
  });
  const kept = useRef(minutes);
  useEffect(() => {
    if (kept.current === minutes) return undefined;
    const timer = setTimeout(() => {
      kept.current = minutes;
      storage.setItem(TIME_BUDGET_STORAGE_KEY, String(minutes));
    }, KEEP_AFTER_MS);
    return () => clearTimeout(timer);
  }, [minutes, storage]);

  const picks = useTimePicks(suggested, long);
  const posters = useMemo(() => picks.map(({ id, item }) => ({ id, title: cardTitleOf(item), posterUri: posterUriOf(client, item, POSTER_HEIGHT) })), [picks, client]);
  const now = useMinuteOfDay(front);
  const fits = timeBudgetFits(picks, minutes);
  const endless = timeBudgetEndless(minutes);
  const model = useMemo<TimeBudgetModel | null>(
    () =>
      posters.length === 0
        ? null
        : {
            title: t("timeTitle"),
            hint: t("timeHint"),
            time: endless ? `${timeBudgetText(minutes)} ${t("timePlus")}` : timeBudgetText(minutes),
            share: timeBudgetShare(minutes),
            ends: t("timeEnd", { time: timeBudgetEnd(now, minutes) }),
            count: fits === 0 ? t("timeNone") : t("timeCount", { count: fits }),
            picks: posters,
            fits,
          },
    [posters, t, minutes, endless, now, fits],
  );
  const live = useRef(picks);
  live.current = picks;
  const itemAt = useCallback((index: number) => live.current[index]?.item, []);
  return { model, itemAt };
}

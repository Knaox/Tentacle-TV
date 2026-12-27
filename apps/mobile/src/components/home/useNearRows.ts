import { useCallback, useEffect, useMemo, useState } from "react";
import { useWindowDimensions } from "react-native";
import { runOnJS, useAnimatedReaction, useSharedValue, type SharedValue } from "react-native-reanimated";
import { useCoreQuery } from "@tentacle-tv/api-client";
import type { HomeRowModel } from "@tentacle-tv/core/generated/HomeRowModel";
import { RECO_PAGE } from "@/components/reco/recoPage";

/** Une rangée et son titre, à peu près : de quoi savoir combien le doigt en a découvert. */
const ROW_HEIGHT = 270;
/**
 * Les rangées à monter : celles qu'on voit, et deux d'avance ; `above` : ce que la scène prend au-dessus d'elles. Une rangée lit ses titres et ses images quand elle se monte ;
 * ce qu'on n'atteindra pas ne se demande pas. Une rangée vide ne tient aucune place : elle en fait monter une autre.
 */
export function useNearRows(rows: readonly HomeRowModel[], scrolled: SharedValue<number>, above: number) {
  const { height } = useWindowDimensions();
  // Ce qu'un écran montre des rangées avant tout geste : sur un iPad debout, ou sans scène, bien plus d'une.
  const under = height - above;
  const [reached, setReached] = useState(() => rowsIn(under));
  const [empty, setEmpty] = useState<ReadonlySet<string>>(NONE);
  const furthest = useSharedValue(reached);
  useAnimatedReaction(
    () => rowsIn(scrolled.value + under),
    (step) => {
      // Une rangée montée le reste : seule celle qu'on n'avait jamais atteinte le dit à React. Remonter la page, ou y
      // redescendre, ne redessine rien.
      if (step <= furthest.value) return;
      furthest.value = step;
      runOnJS(setReached)(step);
    },
    [under],
  );
  const [deepest, setDeepest] = useState(reached);
  // Une rangée par image : montées d'un bloc, elles retenaient le fil JavaScript, et tout ce qui attendait derrière.
  useEffect(() => {
    if (reached <= deepest) return undefined;
    const next = requestAnimationFrame(() => setDeepest(deepest + 1));
    return () => cancelAnimationFrame(next);
  }, [reached, deepest]);
  const onEmpty = useCallback((key: string, is: boolean) => setEmpty((was) => {
    if (was.has(key) === is) return was;
    const next = new Set(was);
    if (is) next.add(key); else next.delete(key);
    return next;
  }), []);
  const most = deepest + 2;
  const shown = useMemo(() => {
    let full = 0;
    const end = rows.findIndex(({ key }) => !empty.has(key) && ++full > most);
    return end < 0 ? rows : rows.slice(0, end);
  }, [rows, most, empty]);

  const hasReco = shown.some(({ source }) => source === "reco");
  const page = useCoreQuery(hasReco ? RECO_PAGE : null, { select: servedKeys });
  const servedRowKeys = page.data;
  // La puce des plateformes va à la première rangée recommandée que la page sert.
  const first = useCoreQuery(servedRowKeys ? {
    domain: "library", type: "homeFirstServedRecoRow", servedRowKeys, rows: rows.map(({ key }) => ({ key, enabled: true })),
  } : null);
  return { rows: shown, onEmpty, chip: first.data ?? null };
}

/** Combien de rangées entières tiennent dans cette hauteur. */
function rowsIn(points: number): number {
  "worklet";
  return Math.floor(Math.max(0, points) / ROW_HEIGHT);
}

const NONE: ReadonlySet<string> = new Set();
const servedKeys = (view: { rows: { key: string }[] }) => view.rows.map(({ key }) => key);

import { useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";
import { runOnJS, useSharedValue, type SharedValue } from "react-native-reanimated";
import { useCalm } from "../motion/calm";
import { motionTo } from "../motion/motion";
import type { SkinColors } from "../skin/skin";

/**
 * Le fondu de la SCÈNE, sur deux calques : l'image du titre, son voile et la
 * couleur de la page changent ENSEMBLE (artefact « Mue TV » : 500 ms). Le titre
 * neuf se pose sur le calque de derrière et n'entre, par-dessus l'ancien resté
 * plein, qu'une fois son image CHARGÉE — jamais un vide entre deux titres.
 *
 * Le PREMIER titre de la page se pose dès le rendu qui l'apporte : la page naît
 * dans sa couleur, et son image se demande avec elle, avant tout le reste.
 *
 * Un changement qui arrive pendant un fondu le presse (`HURRY_MS`), et seul le
 * DERNIER passe : une rafale de flèches rattrape le titre visé dès qu'il se
 * pose. Le fondu fini, l'ancien calque s'éteint sur le fil d'interface, puis se
 * vide : une image cachée ne reste pas en mémoire.
 */
export interface SceneItem {
  /** L'identité du décor : même image, même couleur, aucun fondu. */
  key: string;
  uri: string | null;
  colors: SkinColors;
}

export type SceneLayerIndex = 0 | 1;

export interface SceneLayers {
  items: readonly [SceneItem | null, SceneItem | null];
  /** Les calques, du dessous au dessus. */
  order: readonly [SceneLayerIndex, SceneLayerIndex];
  opacities: readonly [SharedValue<number>, SharedValue<number>];
  /** Le calque qui entre en fondu ; `null` : celui du dessus est posé. */
  incoming: SceneLayerIndex | null;
  /** L'image d'un calque est là (ou ne viendra pas) : il peut entrer. */
  onSettled: (layer: SceneLayerIndex, key: string) => void;
}

const FADE_MS = 500;
const HURRY_MS = 90;

interface State {
  items: [SceneItem | null, SceneItem | null];
  front: SceneLayerIndex;
  incoming: SceneLayerIndex | null;
}

export function useSceneLayers(item: SceneItem | null): SceneLayers {
  const reduced = useCalm();
  const [kept, setState] = useState<State>(() => ({ items: [item, null], front: 0, incoming: null }));
  let state = kept;
  if (item && !kept.items[kept.front]) {
    // Pendant le rendu, jamais dans un effet : la page n'a pas une image à la couleur de la marque.
    state = { ...kept, items: kept.front === 0 ? [item, kept.items[1]] : [kept.items[0], item] };
    setState(state);
  }
  const live = useRef(state);
  live.current = state;
  const opacity0 = useSharedValue(1);
  const opacity1 = useSharedValue(0);
  const latest = useRef(item);
  latest.current = item;
  /** Le calque en route : il attend son image, ou il entre. */
  const busy = useRef<"waiting" | "entering" | null>(null);
  /** Le décor dont l'image est chargée, calque par calque. */
  const loaded = useRef<[string | null, string | null]>([null, null]);
  const alive = useRef(true);
  const frame = useRef<number | null>(null);
  useEffect(() => () => {
    alive.current = false;
    if (frame.current !== null) cancelAnimationFrame(frame.current);
  }, []);

  const beginRef = useRef<() => void>(() => undefined);
  const settle = useCallback((layer: SceneLayerIndex) => {
    if (!alive.current) return;
    busy.current = null;
    loaded.current[layer === 0 ? 1 : 0] = null;
    setState((s) => ({ items: layer === 0 ? [s.items[0], null] : [null, s.items[1]], front: layer, incoming: null }));
    // Le dernier titre demandé pendant le fondu passe à son tour.
    frame.current = requestAnimationFrame(() => beginRef.current());
  }, []);

  const enter = useCallback(
    (layer: SceneLayerIndex, ms: number) => {
      busy.current = "entering";
      const front = layer === 0 ? opacity0 : opacity1;
      const back = layer === 0 ? opacity1 : opacity0;
      front.value = motionTo(1, ms, reduced, (finished) => {
        "worklet";
        if (!finished) return;
        back.value = 0;
        runOnJS(settle)(layer);
      });
    },
    [opacity0, opacity1, reduced, settle],
  );

  const begin = useCallback(() => {
    const { items, front, incoming } = live.current;
    const next = latest.current;
    if (!next) return;
    const target: SceneLayerIndex = front === 0 ? 1 : 0;
    if (busy.current === "entering") {
      if (incoming !== null && items[incoming]?.key !== next.key) enter(incoming, HURRY_MS);
      return;
    }
    if (items[front]?.key === next.key) {
      // Revenu au titre affiché avant que l'autre n'entre : rien à faire voir.
      if (busy.current === "waiting") {
        busy.current = null;
        loaded.current[target] = null;
        setState({ items: target === 0 ? [null, items[1]] : [items[0], null], front, incoming: null });
      }
      return;
    }
    if (items[target]?.key === next.key) return;
    busy.current = "waiting";
    (target === 0 ? opacity0 : opacity1).value = 0;
    loaded.current[target] = null;
    setState({ items: target === 0 ? [next, items[1]] : [items[0], next], front, incoming: target });
    // Sans image, aucun `onLoad` ne viendra : il entre tout de suite.
    if (next.uri === null) frame.current = requestAnimationFrame(() => enter(target, FADE_MS));
  }, [opacity0, opacity1, enter]);
  beginRef.current = begin;

  useLayoutEffect(begin, [item, begin]);

  const onSettled = useCallback(
    (layer: SceneLayerIndex, key: string) => {
      loaded.current[layer] = key;
      if (busy.current === "waiting" && live.current.incoming === layer && live.current.items[layer]?.key === key) enter(layer, FADE_MS);
    },
    [enter],
  );

  const top = state.incoming ?? state.front;
  return { items: state.items, order: top === 0 ? [1, 0] : [0, 1], opacities: [opacity0, opacity1], incoming: state.incoming, onSettled };
}

import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import type { View } from "react-native";
import { HERO_SCENE_DELAY_MS, heroStripIndexOf, heroStripKey } from "@tentacle-tv/tv-core";
import { FocusBindingProvider, type FocusBinding } from "../../../src/redesign/focus/focusBinding";
import { HomeView } from "../../../src/redesign/screens/home/HomeView";
import type { BenchData } from "../data/benchData";
import { heroOf, navOf } from "../data/screenModels";
import { heroItems, rowsOf } from "./homeScenes";
import type { BenchScene } from "./types";

/**
 * La bande de l'Accueil parcourue par le VRAI focus, sans télécommande : il va
 * d'une vignette à la suivante, comme DROITE, puis revient (`path`) — le
 * défilement natif de la rangée, la scène qui suit, les vignettes qui s'effacent.
 * À voir focus natif (`--focus=none`) : la photo est prise au bout du parcours.
 */

type TvNode = View & { requestTVFocus?: () => void };
const STEP_MS = 500;

function Walk({ data, path }: { data: BenchData; path: readonly number[] }) {
  const items = useMemo(() => heroItems(data), [data]);
  const [index, setIndex] = useState(0);
  const nodes = useRef(new Map<string, TvNode>()).current;
  const bindings = useRef(new Map<string, FocusBinding>()).current;
  const bind = useCallback((key: string): FocusBinding | undefined => {
    const at = heroStripIndexOf(key);
    if (at === null) return undefined;
    const known = bindings.get(key);
    if (known) return known;
    const binding: FocusBinding = {
      ref: (node: View | null) => {
        if (node) nodes.set(key, node as TvNode);
        else nodes.delete(key);
      },
      onFocus: () => setTimeout(() => setIndex(at), HERO_SCENE_DELAY_MS),
    };
    bindings.set(key, binding);
    return binding;
  }, [bindings, nodes]);
  useEffect(() => {
    const timers = path.map((at, step) => setTimeout(() => nodes.get(heroStripKey(at))?.requestTVFocus?.(), (step + 1) * STEP_MS));
    return () => timers.forEach(clearTimeout);
  }, [path, nodes]);
  const hero = useMemo(() => heroOf(data, items[index], { items, press: "play" }), [data, items, index]);
  const rows = useMemo(() => rowsOf(data).filter((row) => row.key !== "resume"), [data]);
  const nav = useMemo(() => navOf(data, "Home", false), [data]);
  return (
    <FocusBindingProvider bind={bind}>
      <HomeView nav={nav} hero={hero} rows={rows} />
    </FocusBindingProvider>
  );
}

const upTo = (last: number) => Array.from({ length: last + 1 }, (_, i) => i);
const FAR = upTo(7);
const BACK = [...upTo(7), 6, 5, 4, 3, 2];

const group = "Passages";
export const STRIP_SCENES: BenchScene[] = [
  { id: "bande/huitieme", group, label: "Le vrai focus va jusqu'à la huitième reprise", settleMs: (FAR.length + 3) * STEP_MS, render: (data) => <Walk data={data} path={FAR} /> },
  { id: "bande/retour", group, label: "Jusqu'à la huitième, puis revient à la troisième", settleMs: (BACK.length + 3) * STEP_MS, render: (data) => <Walk data={data} path={BACK} /> },
];

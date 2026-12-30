import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { View } from "react-native";
import { NavigationContainer, NavigationIndependentTree, useFocusEffect, useNavigation } from "@react-navigation/native";
import { createNativeStackNavigator } from "@react-navigation/native-stack";
import { HERO_SCENE_DELAY_MS, heroStripIndexOf, heroStripKey, STRIP_ROW } from "@tentacle-tv/tv-core";
import { createFocusStore } from "../../../src/platform/tvos/focus/focusStore";
import { useEntryFocus } from "../../../src/platform/tvos/focus/useEntryFocus";
import { useTitleFollow, useTitleRows } from "../../../src/platform/tvos/focus/useTitleFollow";
import { FocusTarget } from "../../../src/redesign/focus/FocusTarget";
import { useStripIndex } from "../../../src/redesignWiring/hero/useStripIndex";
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

/**
 * On lance une reprise, on revient, et elle remonte en tête — avant, pendant ou
 * après le retour (`hoistMs`). Le focus et la scène doivent être sur ELLE : la
 * recette du 30/12 les avait trouvés sur le film d'à côté. La vraie pile native et
 * les vrais crochets de l'Accueil ; `rail` : puis la barre, et retour au contenu.
 */
type Routes = { Home: undefined; Player: undefined };
const Stack = createNativeStackNavigator<Routes>();
const WALK_MS = 350;
const PLAY_MS = 900;

interface Replay {
  from: number;
  hoistMs: number;
  rail?: boolean;
}

function ReplayedHome({ data, from, hoistMs, rail }: Replay & { data: BenchData }) {
  const [focus] = useState(createFocusStore);
  const [items, setItems] = useState(() => heroItems(data));
  const titles = useMemo(() => items.map((item) => ({ id: item.Id })), [items]);
  const follow = useTitleFollow(focus);
  const index = useStripIndex(focus, titles, follow);
  const { contentKey } = useEntryFocus(focus, heroStripKey(0), undefined, follow);
  useTitleRows(focus, follow, useMemo(() => new Map([[STRIP_ROW, titles]]), [titles]));
  const navigation = useNavigation<{ navigate: (name: "Player") => void }>();
  useEffect(() => {
    const timers = upTo(from).map((at) => setTimeout(() => focus.focusNow(heroStripKey(at)), (at + 1) * WALK_MS));
    timers.push(setTimeout(() => navigation.navigate("Player"), (from + 3) * WALK_MS));
    return () => timers.forEach(clearTimeout);
  }, [focus, from, navigation]);
  const played = useRef(false);
  useFocusEffect(useCallback(() => {
    if (!played.current) {
      played.current = true;
      return undefined;
    }
    const timers = [setTimeout(() => setItems((list) => [list[from], ...list.filter((_, at) => at !== from)]), hoistMs)];
    if (rail) {
      timers.push(setTimeout(() => focus.focusNow("nav:Home"), hoistMs + 900));
      timers.push(setTimeout(() => focus.claim(contentKey() ?? ""), hoistMs + 1_800));
    }
    return () => timers.forEach(clearTimeout);
  }, [focus, from, hoistMs, rail, contentKey]));
  const hero = useMemo(() => heroOf(data, items[index], { items, press: "play" }), [data, items, index]);
  const rows = useMemo(() => rowsOf(data).filter((row) => row.key !== "resume"), [data]);
  const nav = useMemo(() => navOf(data, "Home", false), [data]);
  return <FocusBindingProvider bind={focus.binder}><HomeView nav={nav} hero={hero} rows={rows} /></FocusBindingProvider>;
}

function Played() {
  const navigation = useNavigation<{ goBack: () => void }>();
  useEffect(() => {
    const timer = setTimeout(() => navigation.goBack(), PLAY_MS);
    return () => clearTimeout(timer);
  }, [navigation]);
  return <View style={PLAYED}><FocusTarget focusKey="bande:lecteur" style={PLAYED}>{() => null}</FocusTarget></View>;
}
const PLAYED = { flex: 1, backgroundColor: "#000" } as const;

function Replayed({ data, ...replay }: Replay & { data: BenchData }) {
  return (
    <NavigationIndependentTree>
      <NavigationContainer>
        <Stack.Navigator screenOptions={{ headerShown: false, animation: "none" }}>
          <Stack.Screen name="Home">{() => <ReplayedHome data={data} {...replay} />}</Stack.Screen>
          <Stack.Screen name="Player" component={Played} />
        </Stack.Navigator>
      </NavigationContainer>
    </NavigationIndependentTree>
  );
}

const REPLAYS: ReadonlyArray<Replay & { id: string; label: string }> = [
  { id: "bande/relue-2e", label: "La 2e lancée, en tête 45 ms après le retour", from: 1, hoistMs: 45 },
  { id: "bande/relue-5e", label: "La 5e lancée, en tête 95 ms après le retour", from: 4, hoistMs: 95 },
  { id: "bande/relue-8e", label: "La 8e lancée, en tête 700 ms après le retour", from: 7, hoistMs: 700 },
  { id: "bande/relue-barre", label: "La 2e en tête, puis la barre et retour", from: 1, hoistMs: 700, rail: true },
];

const upTo = (last: number) => Array.from({ length: last + 1 }, (_, i) => i);
const FAR = upTo(7);
const BACK = [...upTo(7), 6, 5, 4, 3, 2];

const group = "Passages";
export const STRIP_SCENES: BenchScene[] = [
  { id: "bande/huitieme", group, label: "Le vrai focus va jusqu'à la huitième reprise", settleMs: (FAR.length + 3) * STEP_MS, render: (data) => <Walk data={data} path={FAR} /> },
  { id: "bande/retour", group, label: "Jusqu'à la huitième, puis revient à la troisième", settleMs: (BACK.length + 3) * STEP_MS, render: (data) => <Walk data={data} path={BACK} /> },
  ...REPLAYS.map(({ id, label, ...replay }): BenchScene => ({
    id, group, label, settleMs: (replay.from + 3) * WALK_MS + PLAY_MS + replay.hoistMs + (replay.rail ? 4_000 : 2_500), render: (data) => <Replayed data={data} {...replay} />,
  })),
];

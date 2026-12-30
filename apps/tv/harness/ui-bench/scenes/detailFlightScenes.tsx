import { useEffect, useRef } from "react";
import { StyleSheet, View } from "react-native";
import { NavigationContainer, NavigationIndependentTree, useNavigation, useNavigationContainerRef } from "@react-navigation/native";
import { createNativeStackNavigator } from "@react-navigation/native-stack";
import { TV_MOTION } from "@tentacle-tv/theme";
import { noteTakeoff } from "../../../src/redesign/motion/flight";
import { NavRail } from "../../../src/redesign/nav/NavRail";
import { OpenCardPage, useOpenCardMetrics } from "../../../src/redesign/openRow/OpenCardPage";
import { OpenRow } from "../../../src/redesign/openRow/OpenRow";
import { DetailView } from "../../../src/redesign/screens/detail/DetailView";
import { useSkin } from "../../../src/redesign/skin/SkinProvider";
import { DEMO, DEMO_LISTS, demoImage, demoItem, demoPalette, demoPoster, demoTitle } from "../data/demo/demoData";
import { demoNav } from "../data/demo/demoNav";
import { cardOf, yearOf } from "../data/models";
import { demoFilm } from "./lettre/fiches";
import type { BenchScene } from "./types";

/**
 * L'ENVOL sur la VRAIE fiche, en photos : une affiche d'une rangée devient
 * l'image de `DetailView`, puis y retourne. La photo est prise à heure fixe
 * (`settleMs`) ; chaque scène ouvre — ou quitte — la fiche tant de millisecondes
 * AVANT elle : `passage/fiche-300` montre l'envol à 300 ms.
 */
const SETTLE = 2_600;
const IDS = DEMO_LISTS.latestShorts.slice(0, 7);

type Routes = { List: undefined; Page: undefined };
const Stack = createNativeStackNavigator<Routes>();

interface Trip {
  /** Quand la fiche s'ouvre, et quand on la quitte, après le montage. */
  openAt: number;
  backAt?: number;
  id: string;
}

function List({ trip }: { trip: Trip }) {
  const { bg } = useSkin();
  const nav = useNavigation<{ navigate: (name: "Page") => void }>();
  const metrics = useOpenCardMetrics();
  const card = useRef<View>(null);
  useEffect(() => {
    // Ce que fait la cible quand OK s'enfonce, puis se relâche.
    const press = setTimeout(() => noteTakeoff(card.current, { uri: demoPoster(trip.id), palette: demoPalette(trip.id) }), trip.openAt - 90);
    const open = setTimeout(() => nav.navigate("Page"), trip.openAt);
    return () => {
      clearTimeout(press);
      clearTimeout(open);
    };
  }, [nav, trip]);
  return (
    <View style={[styles.fill, { backgroundColor: bg }]}>
      <OpenCardPage>
        <View style={styles.row}>
          <OpenRow rowKey="vol" title="Derniers courts métrages" cards={[trip.id, ...IDS.filter((id) => id !== trip.id)].map((id) => cardOf(DEMO, demoItem(id), yearOf(demoItem(id))))} metrics={metrics} inset={168} />
          {/* La place de la première affiche. */}
          <View ref={card} collapsable={false} pointerEvents="none" style={[styles.first, { width: metrics.posterWidth, height: metrics.height }]} />
        </View>
      </OpenCardPage>
      <NavRail {...demoNav("Home")} />
    </View>
  );
}

function Page({ trip }: { trip: Trip }) {
  const nav = useNavigation<{ goBack: () => void }>();
  const { openAt, backAt } = trip;
  useEffect(() => {
    if (backAt === undefined) return undefined;
    const timer = setTimeout(() => nav.goBack(), backAt - openAt);
    return () => clearTimeout(timer);
  }, [nav, openAt, backAt]);
  return <DetailView {...demoFilm(trip.id)} />;
}

function Trip({ trip }: { trip: Trip }) {
  const ref = useNavigationContainerRef<Routes>();
  return (
    <NavigationIndependentTree>
      <NavigationContainer ref={ref}>
        <Stack.Navigator screenOptions={{ headerShown: false, animation: "fade", animationDuration: TV_MOTION.page.fadeMs, gestureEnabled: false }}>
          <Stack.Screen name="List">{() => <List trip={trip} />}</Stack.Screen>
          <Stack.Screen name="Page">{() => <Page trip={trip} />}</Stack.Screen>
        </Stack.Navigator>
      </NavigationContainer>
    </NavigationIndependentTree>
  );
}

const group = "Passages";
const scene = (id: string, label: string, trip: Trip): BenchScene => ({
  id: `passage/${id}`,
  group,
  label,
  settleMs: SETTLE,
  images: () => [...IDS.map(demoPoster), demoPoster(trip.id), ...demoTitle(trip.id).backdrops.map(demoImage)],
  render: () => <Trip trip={trip} />,
});

export const DETAIL_FLIGHT_SCENES: BenchScene[] = [
  ...[120, 260, 420, 900].map((ms) => scene(`fiche-${ms}`, `Une affiche devient la fiche, à ${ms} ms`, { id: "tos", openAt: SETTLE - ms })),
  ...[80, 180, 320].map((ms) => scene(`fiche-retour-${ms}`, `La fiche rentre dans sa carte, à ${ms} ms`, { id: "tos", openAt: 400, backAt: SETTLE - ms })),
  ...[260, 900].map((ms) => scene(`fiche-affiche-${ms}`, `Sans image de fond : l'affiche se pose à droite, à ${ms} ms`, { id: "forbidden", openAt: SETTLE - ms })),
];

const styles = StyleSheet.create({
  fill: { flex: 1 },
  row: { marginTop: 360 },
  first: { position: "absolute", left: 168, top: 72 },
});

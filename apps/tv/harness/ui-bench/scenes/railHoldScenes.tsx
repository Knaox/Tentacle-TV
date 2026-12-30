import { cloneElement, useEffect, useRef, useState, type ReactElement } from "react";
import { StyleSheet, Text, View } from "react-native";
import { NavigationContainer, NavigationIndependentTree, useNavigationContainerRef, type RouteProp } from "@react-navigation/native";
import { createNativeStackNavigator } from "@react-navigation/native-stack";
import { EVENING_KEY, STATUS_ANCHOR_KEY, requestRowKey } from "@tentacle-tv/tv-core";
import { useFocusStore } from "../../../src/platform/tvos/focus/focusStore";
import { useEntryFocus } from "../../../src/platform/tvos/focus/useEntryFocus";
import { PageHold } from "../../../src/redesign/focus/FocusAnchor";
import { FocusBindingProvider } from "../../../src/redesign/focus/focusBinding";
import { FocusTarget } from "../../../src/redesign/focus/FocusTarget";
import { NavRail } from "../../../src/redesign/nav/NavRail";
import type { DetailViewProps } from "../../../src/redesign/screens/detail/DetailView";
import { ScreenSkeleton } from "../../../src/redesign/screens/overlays/ScreenSkeleton";
import { fonts } from "../../../src/redesign/theme/tokens";
import { useBenchData, type BenchData } from "../data/benchData";
import { demoNav } from "../data/demo/demoNav";
import { BROWSE_SCENES } from "./browseScenes";
import { COLLECTION_SCENES } from "./collectionScenes";
import { DETAIL_SCENES } from "./detailScenes";
import { FOR_YOU_SCENES } from "./forYouScenes";
import { ACCUEIL } from "./lettre/accueil";
import { BIBLIOTHEQUES } from "./lettre/bibliotheques";
import { FICHES } from "./lettre/fiches";
import { REQUEST_SCENES } from "./requestScenes";
import type { BenchScene } from "./types";

/**
 * Les pages À BARRE sur un serveur lent : chacune est POUSSÉE dans une vraie
 * pile native, se charge, puis reçoit son contenu, sous le vrai magasin et la
 * vraie entrée de l'app (`useEntryFocus`, `PageHold`). L'écran dit la suite des
 * cibles qui ont porté le focus NATIF : l'ancre, puis l'entrée, et rien d'autre —
 * pas de détour par la barre. À photographier avec `--focus=none`.
 *
 * Le témoin, une fiche sans ancre : ici, tvOS met le focus dans la barre, puis le
 * reprend — le détour qu'on ne veut pas. Dans l'app, la recette l'a vu pire : aucun
 * focus du tout, et Retour qui ferme l'app. Le banc ne rejoue PAS ce cas-là.
 */

const ALL = [...DETAIL_SCENES, ...COLLECTION_SCENES, ...BROWSE_SCENES, ...REQUEST_SCENES, ...FOR_YOU_SCENES, ...ACCUEIL, ...BIBLIOTHEQUES, ...FICHES];
const scene = (id: string) => (data: BenchData) => {
  const found = ALL.find((candidate) => candidate.id === id);
  if (!found) throw new Error(`scène ${id} absente`);
  return found.render(data);
};

type Shown = (data: BenchData) => ReturnType<BenchScene["render"]>;
interface Step {
  label: string;
  waiting: Shown;
  ready: Shown;
  entry: string;
  /** Le témoin : sans l'ancre. */
  bare?: boolean;
  /** L'utilisateur ouvre la barre pendant le chargement. */
  visitsRail?: boolean;
  /** Ce qui porte le focus pendant l'attente, puis une fois le contenu là. */
  expected: readonly [string, string];
}

const NOBODY = "aucun";
const step = (label: string, waiting: string, ready: string, entry: string, extra: Partial<Step> = {}): Step => ({
  label, waiting: scene(waiting), ready: scene(ready), entry, expected: [STATUS_ANCHOR_KEY, entry], ...extra,
});
/** La fiche qui se charge : la MÊME vue, sans son en-tête — la barre ne se remonte pas quand le contenu arrive. */
const film = scene("lettre/fiche-film");
const loadingFilm: Shown = (data) => cloneElement(film(data) as ReactElement<DetailViewProps>, { header: null, actions: undefined });
const fiche = (label: string, extra: Partial<Step> = {}): Step => ({ label, waiting: loadingFilm, ready: film, entry: "detail:primary", expected: [STATUS_ANCHOR_KEY, "detail:primary"], ...extra });
const skeleton = () => <ScreenSkeleton nav={demoNav("Home")} />;

const STEPS: readonly Step[] = [
  fiche("témoin, une fiche sans ancre : le détour", { bare: true, expected: ["nav:Search", "detail:primary"] }),
  fiche("Une fiche"),
  step("Ma liste", "collection/chargement", "lettre/ma-liste", EVENING_KEY),
  step("Mes favoris", "collection/chargement", "lettre/favoris", "group:0:0"),
  step("Une personne", "parcourir/personne-chargement", "lettre/personne", "person:0"),
  step("Mes demandes", "demandes/page-chargement", "lettre/demandes", requestRowKey("movie:1")),
  step("Pour vous", "pour-vous/chargement", "lettre/pour-vous", "hero:primary"),
  { label: "Silhouette avec la barre", waiting: skeleton, ready: skeleton, entry: STATUS_ANCHOR_KEY, expected: [STATUS_ANCHOR_KEY, STATUS_ANCHOR_KEY] },
  fiche("La barre ouverte pendant le chargement", { visitsRail: true, expected: ["nav:Home", "nav:Home"] }),
];

/** Passé 600 ms, un focus dans la barre est celui de l'utilisateur (tv-core `ARRIVAL_RAIL_IS_USER_MS`). */
const VISIT_MS = 720;
const READY_MS = 1000;
const END_MS = 1750;
const GAP_MS = 250;

interface Told { waiting: string; ready: string; path: string[] }
const told: Told[] = [];

type Routes = { List: undefined; Page: { index: number } };
const Stack = createNativeStackNavigator<Routes>();

/** L'écran d'où l'on part, comme l'accueil : sa carte tient le focus par l'entrée de l'app, réclamée à chaque retour. */
function List() {
  const focus = useFocusStore();
  useEntryFocus(focus, "list:card");
  return (
    <FocusBindingProvider bind={focus.binder}>
      <FocusTarget focusKey="list:card" style={styles.dot}>{() => null}</FocusTarget>
      <NavRail {...demoNav("Home")} />
    </FocusBindingProvider>
  );
}

function Page({ route }: { route: RouteProp<Routes, "Page"> }) {
  const { index } = route.params;
  const { waiting, ready, entry, bare, visitsRail } = STEPS[index];
  const data = useBenchData();
  const focus = useFocusStore();
  const [arrived, setArrived] = useState(false);
  const { anchored } = useEntryFocus(focus, arrived && entry !== STATUS_ANCHOR_KEY ? entry : null);
  useEffect(() => {
    const mine: Told = { waiting: NOBODY, ready: NOBODY, path: [] };
    told[index] = mine;
    const stop = focus.subscribe((key, focused) => {
      if (focused) mine.path.push(key);
    });
    const timers = [
      visitsRail ? setTimeout(() => focus.claim("nav:Home"), VISIT_MS) : undefined,
      setTimeout(() => {
        mine.waiting = focus.focusedKey() ?? NOBODY;
        setArrived(true);
      }, READY_MS),
      setTimeout(() => {
        mine.ready = focus.focusedKey() ?? NOBODY;
      }, END_MS - 20),
    ];
    return () => {
      stop();
      timers.forEach(clearTimeout);
    };
  }, [focus, index, visitsRail]);
  if (!data) return null;
  return (
    <FocusBindingProvider bind={focus.binder}>
      <PageHold anchored={anchored && !bare}>{(arrived ? ready : waiting)(data)}</PageHold>
    </FocusBindingProvider>
  );
}

/** Les étapes `from` à `to` (exclu). */
function RailTour({ from, to }: { from: number; to: number }) {
  const nav = useNavigationContainerRef<Routes>();
  const [done, setDone] = useState(false);
  const at = useRef(from);
  useEffect(() => {
    told.length = 0;
    const next = () => {
      if (at.current >= to) return setDone(true);
      nav.navigate("Page", { index: at.current });
      at.current += 1;
      timer = setTimeout(() => {
        nav.goBack();
        timer = setTimeout(next, GAP_MS);
      }, END_MS);
    };
    let timer = setTimeout(next, 600);
    return () => clearTimeout(timer);
  }, [nav, to]);
  return (
    <View style={styles.root}>
      {done ? <Table from={from} to={to} /> : (
        <NavigationIndependentTree>
          <NavigationContainer ref={nav}>
            <Stack.Navigator screenOptions={{ headerShown: false, animation: "fade", animationDuration: 200, gestureEnabled: false }}>
              <Stack.Screen name="List" component={List} />
              <Stack.Screen name="Page" component={Page} />
            </Stack.Navigator>
          </NavigationContainer>
        </NavigationIndependentTree>
      )}
    </View>
  );
}

function Table({ from, to }: { from: number; to: number }) {
  return (
    <View style={styles.table}>
      {STEPS.slice(from, to).map(({ label, expected, visitsRail, bare }, index) => {
        const { waiting, ready, path } = told[from + index] ?? { waiting: "?", ready: "?", path: [] };
        const detour = !visitsRail && !bare && path.some((key) => key.startsWith("nav:"));
        const right = waiting === expected[0] && ready === expected[1] && !detour;
        return (
          <View key={label}>
            <Text style={[styles.line, { color: right ? "#7fe0a0" : "#ff7f7f" }]}>{`${right ? "✓" : "✗"}  ${label} : attente ${waiting}, puis ${ready}`}</Text>
            <Text style={styles.path}>{`le focus est passé par : ${path.join(" → ") || "rien"}`}</Text>
          </View>
        );
      })}
    </View>
  );
}

const styles = StyleSheet.create({
  root: { flex: 1, backgroundColor: "#120a1e" },
  dot: { position: "absolute", left: 200, top: 200, width: 40, height: 40 },
  table: { paddingHorizontal: 80, paddingTop: 50, gap: 12 },
  line: { ...fonts.semibold, fontSize: 32, lineHeight: 44 },
  path: { ...fonts.medium, fontSize: 23, lineHeight: 32, color: "#b9aecb", marginLeft: 42 },
});

const HALF = 5;
const tour = (id: string, label: string, from: number, to: number): BenchScene => ({
  id: `focus/${id}`, group: "Focus", label, settleMs: 600 + (to - from) * (END_MS + GAP_MS) + 5000, render: () => <RailTour from={from} to={to} />,
});

export const RAIL_HOLD_SCENES: BenchScene[] = [
  tour("pages-a-barre", "Serveur lent : qui tient le focus d'une page à barre", 0, HALF),
  tour("pages-a-barre-suite", "Serveur lent : la suite, et la barre ouverte en route", HALF, STEPS.length),
];

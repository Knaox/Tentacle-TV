import { useCallback, useEffect, useRef, useState } from "react";
import { Image, ScrollView, StyleSheet, Text, View } from "react-native";
import { NavigationContainer, NavigationIndependentTree, useNavigation, useNavigationContainerRef } from "@react-navigation/native";
import { createNativeStackNavigator } from "@react-navigation/native-stack";
import { TV_MOTION } from "@tentacle-tv/theme";
import { CARD_FOCUS_SCALE } from "../../../src/redesign/cards/cardFocus";
import { CardFrame } from "../../../src/redesign/cards/CardFrame";
import { PillButton } from "../../../src/redesign/controls/PillButton";
import { FocusTarget } from "../../../src/redesign/focus/FocusTarget";
import { ArrivalPage, useRiseDelay } from "../../../src/redesign/motion/ArrivalPage";
import { noteTakeoff } from "../../../src/redesign/motion/flight";
import { PageBody } from "../../../src/redesign/motion/PageBody";
import { Rise, RiseGroup } from "../../../src/redesign/motion/rise";
import { NavRail } from "../../../src/redesign/nav/NavRail";
import { ListRow } from "../../../src/redesign/list/ListRow";
import { SidePanel } from "../../../src/redesign/panel/SidePanel";
import { SceneArt, SceneVeil } from "../../../src/redesign/scene/SceneArt";
import { SkinProvider, useSkin } from "../../../src/redesign/skin/SkinProvider";
import { DisplayTitle } from "../../../src/redesign/text/DisplayTitle";
import { text } from "../../../src/redesign/theme/tokens";
import { DEMO, DEMO_LISTS, demoImage, demoPoster, demoTitle } from "../data/demo/demoData";
import { demoNav } from "../data/demo/demoNav";
import { ACCUEIL } from "./lettre/accueil";
import type { BenchScene } from "./types";
import { ENCRE } from "../data/encre";

/**
 * Les PASSAGES d'une page à l'autre, joués seuls et en boucle sur la vraie pile
 * native, aux données de l'artefact — à filmer (`film.sh`) à côté de lui :
 * - `passage/envol` : une affiche s'ouvre en fiche, puis la fiche y retourne ;
 * - `passage/envol-sans-carte` : la même, mais la carte a disparu entre-temps — la
 *   fiche descend et s'efface, aucune image ne part vers un cadre vide ;
 * - `passage/barre` : la barre s'ouvre et pousse la page, puis se referme ;
 * - `passage/volet` : un volet arrive, la page recule, puis il s'en va ;
 * - `passage/accueil-volet` : le même, sur l'accueil PLEIN — ce que coûte une page
 *   chargée de cartes qui recule ;
 * - `passage/focus` : le focus va d'une affiche à sa voisine, et revient. Il est
 *   posé par la scène : sans geste, tvOS ne dit aucun sens, et l'image ne se
 *   penche pas (`TentacleFocusTilt.m`) — cela se voit à la télécommande.
 */

const CARD = { width: 280, height: 420, radius: 20 } as const;
const IDS = DEMO_LISTS.latestShorts;
/** La carte qui s'ouvre : la première, à la place où l'artefact ouvre la sienne. */
const AT = 0;
const STEP_MS = 2_400;

type Routes = { List: undefined; Page: undefined };
const Stack = createNativeStackNavigator<Routes>();

/** `vanishing` : la rangée se vide pendant que la fiche est ouverte ; au retour, la carte n'est plus là. */
function List({ vanishing = false }: { vanishing?: boolean }) {
  const { bg } = useSkin();
  const nav = useNavigation<{ navigate: (name: "Page") => void }>();
  const card = useRef<View>(null);
  const [focused, setFocused] = useState(true);
  const [there, setThere] = useState(true);
  const open = useCallback(() => {
    // Ce que fait la cible quand OK s'enfonce, puis se relâche.
    noteTakeoff(card.current, { uri: demoPoster(IDS[AT]), scale: CARD_FOCUS_SCALE });
    setTimeout(() => nav.navigate("Page"), 90);
    if (!vanishing) return;
    setTimeout(() => setThere(false), STEP_MS / 2);
    setTimeout(() => setThere(true), 1.7 * STEP_MS);
  }, [nav, vanishing]);
  useEffect(() => {
    const timer = setInterval(open, 2 * STEP_MS);
    const first = setTimeout(open, STEP_MS / 2);
    return () => {
      clearInterval(timer);
      clearTimeout(first);
    };
  }, [open]);
  return (
    <View style={[styles.fill, { backgroundColor: bg }]}>
      <Text style={[text.d3, { color: ENCRE.ink }, styles.heading]}>Derniers courts métrages</Text>
      <Text style={[text.d3, { color: ENCRE.ink }, styles.heading, { top: 643 }]}>Ma liste</Text>
      <View style={[styles.row, { top: 715 }]}>
        {DEMO_LISTS.homeList.map((id) => (
          <View key={id} style={CARD}><CardFrame {...CARD} focused={false}><Poster id={id} /></CardFrame></View>
        ))}
      </View>
      <View style={styles.row}>
        {(there ? IDS.slice(0, 6) : []).map((id, index) => (
          <View key={id} ref={index === AT ? card : undefined} style={CARD}>
            <CardFrame {...CARD} focused={focused && index === AT}>
              <Poster id={id} />
            </CardFrame>
          </View>
        ))}
      </View>
      <FocusTarget focusKey="passage:liste" style={styles.anchor} onFocusChange={setFocused}>{() => null}</FocusTarget>
      <NavRail {...demoNav("Home")} />
    </View>
  );
}

function Page() {
  const id = IDS[AT];
  const title = demoTitle(id);
  const nav = useNavigation<{ goBack: () => void }>();
  useEffect(() => {
    const timer = setTimeout(() => nav.goBack(), STEP_MS);
    return () => clearTimeout(timer);
  }, [nav]);
  return (
    <SkinProvider skin={title.skin}>
      <PageBodyOf imageUri={demoImage(title.backdrops[0])} id={id} />
    </SkinProvider>
  );
}

function PageBodyOf({ imageUri, id }: { imageUri: string; id: string }) {
  const { bg } = useSkin();
  const title = demoTitle(id);
  return (
    <ArrivalPage ground={bg} imageUri={imageUri} veil={<SceneVeil skin={title.skin} />}>
      <PageBody>
        <SceneArt uri={imageUri} skin={title.skin} />
        <Words id={id} />
      </PageBody>
      <NavRail {...demoNav("")} />
    </ArrivalPage>
  );
}

function Words({ id }: { id: string }) {
  const title = demoTitle(id);
  const skin = useSkin();
  return (
    <View style={styles.words}>
      <RiseGroup delayMs={useRiseDelay()}>
        <Rise index={0}><DisplayTitle width={1080}>{title.title}</DisplayTitle></Rise>
        <Rise index={1}><Text style={[text.meta, styles.meta, { color: skin.ink2 }]}>{`${title.year}   ${title.genres.join(", ")}`}</Text></Rise>
        <Rise index={2}><Text style={[text.body, { color: skin.ink2, width: 952 }]} numberOfLines={3}>{title.overview}</Text></Rise>
        <Rise index={3} style={styles.actions}>
          <PillButton variant="brand" icon="play" label="Reprendre" focusKey="passage:lire" />
          <PillButton icon="trailer" label="Bande-annonce" />
        </Rise>
      </RiseGroup>
    </View>
  );
}

function Poster({ id }: { id: string }) {
  return <Image source={{ uri: demoPoster(id) }} style={StyleSheet.absoluteFill} resizeMode="cover" fadeDuration={0} />;
}

const VanishingList = () => <List vanishing />;

function Flight({ vanishing = false }: { vanishing?: boolean }) {
  const ref = useNavigationContainerRef<Routes>();
  return (
    <NavigationIndependentTree>
      <NavigationContainer ref={ref}>
        <Stack.Navigator screenOptions={{ headerShown: false, animation: "fade", animationDuration: TV_MOTION.page.fadeMs, gestureEnabled: false, contentStyle: styles.screen }}>
          <Stack.Screen name="List" component={vanishing ? VanishingList : List} />
          <Stack.Screen name="Page" component={Page} />
        </Stack.Navigator>
      </NavigationContainer>
    </NavigationIndependentTree>
  );
}

/** Une page de film derrière la barre ou un volet qui vont et viennent. */
function Toggling({ kind }: { kind: "rail" | "panel" }) {
  const [on, setOn] = useState(false);
  useEffect(() => {
    const timer = setInterval(() => setOn((now) => !now), STEP_MS / 2);
    return () => clearInterval(timer);
  }, []);
  const title = demoTitle("spring");
  return (
    <SkinProvider skin={title.skin}>
      <View style={styles.fill}>
        <Ground />
        <PageBody pushed={kind === "rail" && on}>
          <SceneArt uri={demoImage("spring")} skin={title.skin} />
          <Words id="spring" />
        </PageBody>
        <NavRail {...demoNav("Home", { expanded: kind === "rail" && on })} />
        {kind === "panel" && on ? <SortPanel /> : null}
      </View>
    </SkinProvider>
  );
}

/** L'accueil de l'artefact, entier, sous un volet qui va et vient. */
const HOME_SCENE = ACCUEIL.find((scene) => scene.id === "lettre/accueil");

function HomeUnderPanel() {
  const [on, setOn] = useState(false);
  useEffect(() => {
    const timer = setInterval(() => setOn((now) => !now), STEP_MS / 2);
    return () => clearInterval(timer);
  }, []);
  return (
    <View style={styles.fill}>
      {HOME_SCENE?.render(DEMO) ?? null}
      {on ? <SortPanel /> : null}
    </View>
  );
}

function SortPanel() {
  return (
    <SidePanel title="Trier">
      <ScrollView showsVerticalScrollIndicator={false}>
        {["Derniers ajouts", "Titre", "Année", "Meilleures notes", "Durée"].map((label, index) => (
          <ListRow key={label} title={label} trailingIcon={index === 0 ? "check" : undefined} focusKey={`passage:tri:${index}`} />
        ))}
      </ScrollView>
    </SidePanel>
  );
}

/** Deux affiches qui se passent le focus. */
function Focusing() {
  const [at, setAt] = useState(0);
  useEffect(() => {
    const timer = setInterval(() => setAt((now) => 1 - now), STEP_MS / 2);
    return () => clearInterval(timer);
  }, []);
  return (
    <View style={styles.fill}>
      <Ground />
      <Text style={[text.d3, { color: ENCRE.ink }, styles.heading]}>Derniers courts métrages</Text>
      <View style={styles.row}>
        {IDS.slice(0, 6).map((id, index) => (
          <View key={id} style={CARD}><CardFrame {...CARD} focused={index === at}><Poster id={id} /></CardFrame></View>
        ))}
      </View>
      <FocusTarget focusKey="passage:focus" style={styles.anchor}>{() => null}</FocusTarget>
      <NavRail {...demoNav("Home")} />
    </View>
  );
}

function Ground() {
  return <View style={[StyleSheet.absoluteFill, { backgroundColor: useSkin().bg }]} />;
}

const group = "Passages";
export const FLIGHT_SCENES: BenchScene[] = [
  { id: "passage/envol", group, label: "Une affiche devient la fiche, et y retourne (en boucle)", settleMs: 600, images: () => [...IDS.slice(0, 6).map(demoPoster), ...DEMO_LISTS.homeList.map(demoPoster), demoImage(demoTitle(IDS[AT]).backdrops[0])], render: () => <Flight /> },
  { id: "passage/envol-sans-carte", group, label: "La carte n'est plus là au retour : la page s'efface (en boucle)", settleMs: 600, images: () => [...IDS.slice(0, 6).map(demoPoster), ...DEMO_LISTS.homeList.map(demoPoster), demoImage(demoTitle(IDS[AT]).backdrops[0])], render: () => <Flight vanishing /> },
  { id: "passage/barre", group, label: "La barre s'ouvre et pousse la page (en boucle)", settleMs: 600, images: () => [demoImage("spring")], render: () => <Toggling kind="rail" /> },
  { id: "passage/volet", group, label: "Un volet arrive, la page recule (en boucle)", settleMs: 600, images: () => [demoImage("spring")], render: () => <Toggling kind="panel" /> },
  { id: "passage/accueil-volet", group, label: "Un volet sur l'accueil plein (en boucle)", settleMs: 600, images: HOME_SCENE?.images, render: () => <HomeUnderPanel /> },
  { id: "passage/focus", group, label: "Le focus va d'une affiche à sa voisine (en boucle)", settleMs: 600, images: () => IDS.slice(0, 6).map(demoPoster), render: () => <Focusing /> },
];

const styles = StyleSheet.create({
  fill: { flex: 1 },
  screen: { backgroundColor: "#160a2c" },
  heading: { position: "absolute", left: 168, top: 93 },
  row: { position: "absolute", left: 168, top: 165, flexDirection: "row", gap: 24 },
  anchor: { position: "absolute", left: 168, top: 60, width: 10, height: 10 },
  words: { position: "absolute", left: 168, bottom: 150, gap: 14 },
  meta: { marginVertical: 12 },
  actions: { flexDirection: "row", gap: 16, marginTop: 22 },
});

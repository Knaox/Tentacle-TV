import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { ScrollView, StyleSheet, View } from "react-native";
import { StatusBar } from "expo-status-bar";
import { GestureHandlerRootView } from "react-native-gesture-handler";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import Animated from "react-native-reanimated";

import { Button, Chips, GutterProvider, INK, Glass, SkinProvider, Txt, useKitSize, useSkin, type SkinMode } from "..";
import { hardFace } from "./hard";
import type { Passage } from "./passages/Passage";
import { SAMPLE_FACES } from "./sampleFaces";
import { PAGES, PAGE_KEYS, type PageKey } from "./pages";

export interface GalleryState {
  page: PageKey;
  skin: string;
  mode: SkinMode;
  /** Sans les commandes de la galerie : une capture à poser à côté de la maquette. */
  bare: boolean;
  /** Une image difficile (`hard.ts`) : la page et ses couleurs. */
  film?: string;
  passage?: Passage;
}

const FACES = [INK, ...SAMPLE_FACES];

/** Pour un banc : `__kit.show({ page: "fiche", mode: "light", bare: true })` depuis l'inspecteur, sans toucher l'écran. */
interface Bench { show: (next: Partial<GalleryState> & { y?: number }) => void }

export function Gallery({ initial }: { initial: GalleryState }) {
  const [state, setState] = useState(initial);
  const scroll = useRef<ScrollView>(null);
  const show = useCallback<Bench["show"]>(({ y, ...next }) => {
    setState((was) => ({ ...was, ...next }));
    if (y !== undefined) setTimeout(() => scroll.current?.scrollTo({ y, animated: false }), 60);
  }, []);
  useEffect(() => { (globalThis as { __kit?: Bench }).__kit = { show }; }, [show]);
  const face = (state.film ? hardFace(state.film) : undefined) ?? FACES.find((one) => one.id === state.skin) ?? INK;
  return (
    <GestureHandlerRootView style={st.fill}>
      <SkinProvider face={face} mode={state.mode}>
        <GalleryPage state={state} show={show} scroll={scroll} />
      </SkinProvider>
    </GestureHandlerRootView>
  );
}

function GalleryPage({ state, show, scroll }: { state: GalleryState; show: Bench["show"]; scroll: React.RefObject<ScrollView | null> }) {
  const { styles } = useSkin();
  const { pad, wide } = useKitSize();
  const insets = useSafeAreaInsets();
  const page = PAGES[state.page];
  const Page = page.Page;
  // Sur tablette, la place de la colonne : la maquette la montre toujours.
  const side = pad && page.shell !== false ? (wide ? 236 : 78) + (wide ? 44 : 38) : undefined;
  return (
    <Animated.View style={[st.fill, styles.fill.bg]}>
      <StatusBar style={state.mode === "dark" || page.scene ? "light" : "dark"} />
      <GutterProvider left={side ?? (pad ? 44 : 20)} right={pad ? 44 : 20}>
        <ScrollView
          key={`${state.page}${state.film ?? ""}`} ref={scroll} style={st.fill} keyboardShouldPersistTaps="handled" showsVerticalScrollIndicator={false}
          contentContainerStyle={{ paddingTop: page.scene ? 0 : insets.top + (pad ? 54 : 62), paddingBottom: insets.bottom + 130 }}
        >
          <Page onSkin={(skin) => show({ skin })} skin={state.skin} mode={state.mode} film={state.film} passage={state.passage} />
        </ScrollView>
      </GutterProvider>
      {state.bare ? null : <Controls state={state} show={show} bottom={insets.bottom + 8} />}
    </Animated.View>
  );
}

const PAGE_CHOICES = PAGE_KEYS.map((key) => ({ key, label: PAGES[key].name }));

function Controls({ state, show, bottom }: { state: GalleryState; show: Bench["show"]; bottom: number }) {
  const [open, setOpen] = useState(false);
  const skins = useMemo(() => FACES.map((face) => ({ key: face.id, label: face.id })), []);
  return (
    <View style={[st.controls, { bottom }]} pointerEvents="box-none">
      {open ? (
        <View style={st.drawer}>
          <Glass radius={26} weight="bar" />
          <GutterProvider left={18} right={18}>
            <View style={st.drawerIn}>
              <Txt kind="caption" tone="ink2">La page</Txt>
              <Chips wrap options={PAGE_CHOICES} value={state.page} onChange={(page) => { show({ page, y: 0 }); setOpen(false); }} />
              <Txt kind="caption" tone="ink2">La peau</Txt>
              <Chips options={skins} value={state.skin} onChange={(skin) => show({ skin })} />
            </View>
          </GutterProvider>
        </View>
      ) : null}
      <View style={st.buttons}>
        <Button kind="glass" size="small" icon="squares_four-regular" onPress={() => setOpen((was) => !was)}>{PAGES[state.page].name}</Button>
        <Button kind="glass" size="small" icon={state.mode === "dark" ? "moon-regular" : "sun-regular"} onPress={() => show({ mode: state.mode === "dark" ? "light" : "dark" })}>
          {state.mode === "dark" ? "Sombre" : "Clair"}
        </Button>
        <Button kind="glass" size="small" icon="palette-regular" onPress={() => show({ skin: FACES[(FACES.findIndex((face) => face.id === state.skin) + 1) % FACES.length].id })}>Peau</Button>
      </View>
    </View>
  );
}

const st = StyleSheet.create({
  fill: { flex: 1 },
  controls: { position: "absolute", left: 12, right: 12, alignItems: "center", gap: 10 },
  buttons: { flexDirection: "row", gap: 8 },
  drawer: { alignSelf: "stretch", maxWidth: 560 },
  drawerIn: { paddingHorizontal: 18, paddingVertical: 18, gap: 12 },
});

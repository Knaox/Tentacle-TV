/**
 * La barre du bas du téléphone : une pilule de verre pour les onglets, et la loupe à côté. Elle se replie
 * en descendant (il ne reste que l'onglet où l'on est) et revient en remontant ; la loupe s'étire et devient
 * le champ de recherche. Le mini-lecteur vit au-dessus, et se glisse au milieu quand elle est repliée.
 */
import { memo, useEffect, useState } from "react";
import { StyleSheet, useWindowDimensions, View } from "react-native";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { GestureDetector } from "react-native-gesture-handler";
import Animated, { useAnimatedStyle, useDerivedValue, useSharedValue } from "react-native-reanimated";
import { SkinFade } from "../../components/SkinGradient";
import { LIT_PILL, SOLID_COVER } from "../../components/measures";
import { TIME, timeTo } from "../../motion";
import { haptic } from "@/utils/haptics";
import { BAR, barBottom, foldedTabBox, isPassing, miniBox, fitTabs, overButtons, pillBox, restingAt, searchBox, type BarState, type Box } from "../barGeometry";
import { MORPH } from "../morph";
import { MorphGlass } from "../MorphGlass";
import { useShellVeil } from "../ShellMotion";
import { useShell } from "../shellStore";
import type { ShellTabs } from "../shellTypes";
import { FLOAT_SHADOW, useSkin } from "../../theme";
import { BarSearch } from "./BarSearch";
import { BarTab } from "./BarTab";
import { RestingTouch } from "./RestingTouch";
import { SlideBlob } from "./SlideBlob";
import { useBarSlide } from "./useBarSlide";
import { useKeyboardLift } from "./useKeyboardLift";

interface TabBarProps {
  shell: ShellTabs;
  /** L'écran regardé est la recherche. */
  searching: boolean;
  /** La barre de la musique : son champ écrit son propre texte. */
  music?: boolean;
  /** L'écran regardé se passe de barre (lecteur, « Qui regarde ? ») : elle descend. */
  gone: boolean;
}

const GROUND_AT = [0, 0.45, 1] as const;
const GROUND = [0, 0.82, 0.94] as const;

const place = ({ x, y, w, h }: Box) => ({ position: "absolute" as const, left: x, top: y, width: w, height: h });

export const TabBar = memo(function TabBar({ shell, searching, music, gone }: TabBarProps) {
  const { styles, mode } = useSkin();
  const { width: screen, fontScale } = useWindowDimensions();
  const safe = useSafeAreaInsets().bottom;
  const bottom = barBottom(safe);
  const folded = useShell((s) => s.folded);
  const Mini = useShell((s) => s.mini);
  const miniShown = useShell((s) => s.miniShown);
  const shadow = { boxShadow: FLOAT_SHADOW[mode] };
  const state: BarState = searching ? "search" : folded ? "folded" : "full";
  const width = screen - 2 * BAR.side;

  const [labels, setLabels] = useState<Record<string, number>>({});
  const measure = (key: string, w: number) => setLabels((now) => (now[key] === w ? now : { ...now, [key]: w }));

  // Le mot et l'icône se rangent avec la pilule : même durée, même courbe, même départ.
  const fold = useSharedValue(state === "full" ? 0 : 1);
  useEffect(() => { fold.value = timeTo(state === "full" ? 0 : 1, TIME.fold); }, [fold, state]);

  const away = useSharedValue(gone ? 1 : 0);
  useEffect(() => { away.value = timeTo(gone ? 1 : 0, TIME.fold); }, [away, gone]);
  const veil = useShellVeil();
  const veiled = veil?.progress;
  const hidden = useDerivedValue(() => Math.max(away.value, veiled?.value ?? 0));
  const lift = useKeyboardLift(searching, bottom);
  // Descendue tout entière, ombre et mini-lecteur compris. Jamais d'opacité : le verre disparaîtrait d'un coup.
  const drop = bottom + BAR.height + BAR.miniRise + 34;
  const passing = useDerivedValue(() => isPassing(hidden.value * drop), [drop]);
  const wrapStyle = useAnimatedStyle(() => ({
    pointerEvents: passing.value ? "none" as const : "box-none" as const,
    transform: [{ translateY: hidden.value * drop - lift.value }],
  }), [drop]);

  const pill = pillBox(state, width);
  const { boxes, size, words } = fitTabs(
    shell.tabs.map(({ key, label, borrowed }) => ({ width: labels[key] ?? label.length * 6, borrowed })), pillBox("full", width).w, fontScale,
  );
  // Aucun onglet allumé (une recherche qui a son propre champ) : repliée, la barre montre le premier.
  const lit = shell.tabs.findIndex((tab) => tab.key === shell.active);
  const at = Math.max(0, lit);
  const slide = useBarSlide({ tabs: shell.tabs, boxes, active: shell.active, enabled: state === "full" && !gone });
  const sliding = slide.over !== null && state === "full";
  // Sous le doigt, la bulle est à `SlideBlob` ; posée, elle est ici, au même endroit.
  const blob = state !== "full" ? foldedTabBox() : lit < 0 || sliding ? null : boxes[at];

  const touchResting = (x: number, y: number) => {
    const target = restingAt(x, y, state, width, boxes, at);
    if (target === "search") shell.openSearch?.();
    else if (target !== null) { haptic("select"); shell.tabs[target]?.onPress(); }
  };

  return (
    // Congédiée, plus rien ne s'y touche dès ce rendu, sans attendre qu'elle ait descendu.
    <View
      pointerEvents={gone || veil?.active ? "none" : "box-none"}
      accessibilityElementsHidden={gone}
      importantForAccessibility={gone ? "no-hide-descendants" : "auto"}
      style={[st.wrap, { bottom, width }]}
    >
    <Animated.View style={[StyleSheet.absoluteFill, wrapStyle]}>
      {/* Derrière les trois boutons du système : la page s'y efface, sans bande ni bord net. */}
      {overButtons(safe) ? <SkinFade role="bg" at={GROUND_AT} alphas={GROUND} style={[st.ground, { bottom: -bottom, height: bottom + BAR.height / 2 }]} /> : null}
      {Mini && miniShown ? (
        <Animated.View layout={MORPH} style={[place(miniBox(state, width)), st.round, shadow]}>
          <Mini layout={state === "folded" ? "folded" : "bar"} />
        </Animated.View>
      ) : null}

      <Animated.View layout={MORPH} style={[place(pill), st.round, shadow]}>
        <MorphGlass radius={BAR.height / 2} />
        <GestureDetector gesture={slide.gesture}>
        <Animated.View layout={MORPH} style={[StyleSheet.absoluteFill, st.clip]} accessibilityRole="tablist">
          {sliding ? <SlideBlob slide={slide} /> : null}
          {blob && mode === "light" ? <Animated.View layout={MORPH} style={[place(blob), st.blob, { opacity: LIT_PILL / SOLID_COVER }, styles.fill.glassSolid]} /> : null}
          {blob ? <Animated.View layout={MORPH} style={[place(blob), st.blob, styles.fill.fill2]} /> : null}
          {shell.tabs.map((tab, index) => {
            const on = index === at;
            return (
              <Animated.View key={tab.key} layout={MORPH} pointerEvents={on || state === "full" ? "auto" : "none"} style={place(on && state !== "full" ? foldedTabBox() : boxes[index])}>
                <BarTab tab={tab} on={sliding ? index === slide.over : on && lit >= 0} shown={on} fold={fold} size={size} word={words[index]} onLabel={measure} hidden={!on && state !== "full"} />
              </Animated.View>
            );
          })}
        </Animated.View>
        </GestureDetector>
      </Animated.View>

      {shell.openSearch ? (
        <Animated.View layout={MORPH} style={[place(searchBox(state, width)), st.round, shadow]}>
          <MorphGlass radius={BAR.height / 2} />
          <BarSearch open={searching} onOpen={shell.openSearch} label={shell.searchLabel} hint={shell.searchHint} on={shell.searchOn} music={music} />
        </Animated.View>
      ) : null}
    </Animated.View>
    <RestingTouch passing={passing} onTouch={touchResting} />
    </View>
  );
});

const st = StyleSheet.create({
  wrap: { position: "absolute", left: BAR.side, height: BAR.height },
  ground: { position: "absolute", left: -BAR.side, right: -BAR.side },
  clip: { overflow: "hidden", borderRadius: BAR.height / 2 },
  blob: { borderRadius: BAR.height / 2 - BAR.inset },
  round: { borderRadius: BAR.height / 2 },
});

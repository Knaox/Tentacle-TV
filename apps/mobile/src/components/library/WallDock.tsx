/**
 * SOUS LE POUCE : comment la bibliothèque est rangée, combien de titres elle montre, et « Au hasard ». Une pièce de verre au
 * milieu, au-dessus de la barre ; la barre repliée, elle descend entre l'onglet et la loupe, à sa hauteur. Avec le mini-lecteur
 * là, elle se tient au-dessus. Seule sa place change : ni sa taille, ni son verre ne se refont. Aucun fondu : le verre
 * d'Apple qui naît sous une opacité ne paraît jamais.
 */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { useAnimatedStyle, useSharedValue, type SharedValue } from "react-native-reanimated";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { FLOAT_SHADOW, Glass, Icon, Press, Spinner, Txt, glassInks, useKitSize, useSkin, type IconName } from "@/kit";
import { useShell, useShellInsets } from "@/kit/shell";
import { BAR, barBottom } from "@/kit/shell/barGeometry";
import { useShellMotion } from "@/kit/shell/ShellMotion";

interface WallDockProps {
  /** « Couleur ». */
  sort: string;
  icon: IconName;
  /** « 800 titres » ; filtrée, « 12 résultats ». */
  count: string;
  narrowed: boolean;
  /** Ce que VoiceOver dit du bouton. */
  label: string;
  onOpen: () => void;
  random: string;
  drawing: boolean;
  onRandom: () => void;
  /** De combien la page a glissé de côté : la pièce, elle, reste où elle est. */
  slide?: SharedValue<number>;
}

const HEIGHT = 54;
/** Ce que la fin d'une page lui laisse, en plus de la barre. */
export const DOCK_FOOT = HEIGHT + 14;
const GAP = 8;

export const WallDock = memo(function WallDock({ sort, icon, count, narrowed, label, onOpen, random, drawing, onRandom, slide }: WallDockProps) {
  const safe = useSafeAreaInsets();
  const insets = useShellInsets();
  const { pad, width } = useKitSize();
  const { styles, mode } = useSkin();
  const mini = useShell((s) => s.miniShown);
  const still = useSharedValue(0);
  const collapsed = useShellMotion()?.collapsed ?? still;
  // Du bas de l'écran à la pièce : au-dessus de la barre et du mini-lecteur ; barre repliée, dans son creux, ou juste au-dessus
  // d'elle si c'est lui qui l'occupe.
  const bar = barBottom(safe.bottom);
  const above = bar + BAR.height + GAP;
  const rest = pad ? Math.max(safe.bottom, 20) + 6 : above + (mini ? BAR.miniRise : 0);
  const low = pad ? rest : mini ? above : bar + (BAR.height - HEIGHT) / 2;
  const place = useAnimatedStyle(() => ({ transform: [{ translateX: slide?.value ?? 0 }, { translateY: (rest - low) * collapsed.value }] }), [rest, low]);
  // Ce que laissent l'onglet et la loupe quand la barre est repliée.
  const most = pad ? 340 : width - 2 * (BAR.side + BAR.height + GAP);
  const inks = glassInks(mode);
  return (
    <View pointerEvents="box-none" style={[st.lane, { left: insets.left, bottom: rest }]}>
      <Animated.View style={[st.dock, { maxWidth: most, boxShadow: FLOAT_SHADOW[mode] }, place]}>
        {/* En clair, le verre de la barre : il s’épaissit seul sur une affiche sombre. */}
        <Glass radius={HEIGHT / 2} weight={mode === "light" ? "control" : "bar"} />
        <Press label={label} onPress={onOpen} style={st.sort} scale={0.97}>
          <Icon name={icon} size={20} tone={narrowed ? "key" : "ink"} />
          <View style={st.words}>
            <Txt kind="buttonSmall" lines={1} maxFontSizeMultiplier={1.2}>{sort}</Txt>
            <Txt kind="tag" tone={narrowed ? inks.lit : inks.word} num lines={1} maxFontSizeMultiplier={1.2} style={st.count}>{count}</Txt>
          </View>
        </Press>
        <Animated.View style={[st.rule, styles.fill.line]} />
        <Press label={random} busy={drawing} onPress={onRandom} style={st.random}>
          {drawing ? <Spinner size={20} /> : <Icon name="shuffle-regular" size={21} />}
        </Press>
      </Animated.View>
    </View>
  );
});

const st = StyleSheet.create({
  lane: { position: "absolute", right: 0, alignItems: "center" },
  dock: { flexDirection: "row", alignItems: "center", height: HEIGHT, borderRadius: HEIGHT / 2 },
  sort: { flexDirection: "row", alignItems: "center", gap: 10, height: HEIGHT, flexShrink: 1, paddingLeft: 18, paddingRight: 14 },
  words: { flexShrink: 1 },
  count: { fontFamily: "Figtree-W500" },
  rule: { width: 1, height: 26 },
  random: { width: 54, height: HEIGHT, alignItems: "center", justifyContent: "center", paddingRight: 3 },
});

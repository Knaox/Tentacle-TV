/**
 * SOUS LE POUCE : comment la bibliothèque est rangée et combien de titres elle montre (on touche, un menu change l'ordre),
 * tout le reste des filtres, et « Au hasard ». Une pièce de verre au
 * milieu, au-dessus de la barre ; la barre repliée, elle descend entre l'onglet et la loupe, à sa hauteur. Avec le mini-lecteur
 * là, elle se tient au-dessus. Seule sa place change : ni sa taille, ni son verre ne se refont. Aucun fondu : le verre
 * d'Apple qui naît sous une opacité ne paraît jamais.
 */
import { memo, useMemo, useRef, useState } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { useAnimatedStyle, useSharedValue, type SharedValue } from "react-native-reanimated";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { useTranslation } from "react-i18next";
import type { WallSort } from "@tentacle-tv/core/generated/WallSort";
import { Dot, FLOAT_SHADOW, Glass, Icon, Press, Spinner, Txt, glassInks, useKitSize, useSkin, type IconName } from "@/kit";
import { Menu, useShell, useShellInsets, type MenuItem } from "@/kit/shell";
import { BAR, barBottom } from "@/kit/shell/barGeometry";
import { useShellMotion } from "@/kit/shell/ShellMotion";

interface WallDockProps {
  sorts: readonly WallSort[];
  /** L'ordre du mur ; toucher le même l'inverse. */
  sort: WallSort;
  descending: boolean;
  onSort: (sort: WallSort) => void;
  /** « 800 titres » ; filtrée, « 12 résultats ». */
  count: string;
  /** Des filtres sont posés. */
  narrowed: boolean;
  onFilters: () => void;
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
/** Plus étroit que ça, l'icône du tri laisse sa place à son nom. */
const NARROW = 390;

const SORT_ICONS: Readonly<Record<string, IconName>> = {
  Color: "palette-fill", DateCreated: "clock-regular", CommunityRating: "star-regular", ProductionYear: "calendar_blank-regular", Runtime: "hourglass-regular",
};

export const WallDock = memo(function WallDock({ sorts, sort, descending, onSort, count, narrowed, onFilters, random, drawing, onRandom, slide }: WallDockProps) {
  const { t } = useTranslation(["library", "common", "mue"]);
  const anchor = useRef<View>(null);
  const [choosing, setChoosing] = useState(false);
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
  const name = t(sort.label as "mue:library.sortColor");
  const arrow: IconName = descending ? "sort_descending-regular" : "sort_ascending-regular";
  const items = useMemo<MenuItem[]>(() => sorts.map((one) => {
    const on = one.by === sort.by;
    return {
      key: one.by, title: t(one.label as "mue:library.sortColor"), icon: on && one.by !== "Color" ? arrow : SORT_ICONS[one.by] ?? "sort_ascending-regular", on,
      note: on ? t("library:reverseOrder") : undefined, onPress: () => onSort(one),
    };
  }), [sorts, sort, arrow, onSort, t]);
  return (
    <View pointerEvents="box-none" style={[st.lane, { left: insets.left, bottom: rest }]}>
      <Animated.View style={[st.dock, { maxWidth: most, boxShadow: FLOAT_SHADOW[mode] }, place]}>
        {/* En clair, le verre de la barre : il s’épaissit seul sur une affiche sombre. */}
        <Glass radius={HEIGHT / 2} weight={mode === "light" ? "control" : "bar"} />
        {/* Le menu sort de la pièce entière, et y retourne. */}
        <View ref={anchor} collapsable={false} pointerEvents="none" style={StyleSheet.absoluteFill} />
        <Press label={`${t("library:sortedBy", { sort: name })}. ${count}`} hint={t("common:sortBy")} onPress={() => setChoosing(true)} style={st.sort} scale={0.97}>
          {width < NARROW ? null : <Icon name={sort.by === "Color" ? SORT_ICONS.Color : arrow} size={19} />}
          <View style={st.words}>
            <Txt kind="buttonSmall" lines={1} maxFontSizeMultiplier={1.2}>{name}</Txt>
            <Txt kind="tag" tone={narrowed ? inks.lit : inks.word} num lines={1} maxFontSizeMultiplier={1.2} style={st.count}>{count}</Txt>
          </View>
        </Press>
        <Animated.View style={[st.rule, styles.fill.line]} />
        <Press label={t("common:sortAndFilter")} state={{ selected: narrowed }} onPress={onFilters} style={st.act}>
          <Icon name="funnel-regular" size={20} />
          {narrowed ? <Dot style={st.dot} /> : null}
        </Press>
        <Press label={random} busy={drawing} onPress={onRandom} style={[st.act, st.last]}>
          {drawing ? <Spinner size={20} /> : <Icon name="shuffle-regular" size={21} />}
        </Press>
      </Animated.View>
      <Menu anchor={anchor} visible={choosing} onClose={() => setChoosing(false)} title={t("common:sortBy")} items={items} />
    </View>
  );
});

const st = StyleSheet.create({
  lane: { position: "absolute", right: 0, alignItems: "center" },
  dock: { flexDirection: "row", alignItems: "center", height: HEIGHT, borderRadius: HEIGHT / 2 },
  sort: { flexDirection: "row", alignItems: "center", gap: 9, height: HEIGHT, flexShrink: 1, paddingLeft: 18, paddingRight: 12 },
  words: { flexShrink: 1 },
  count: { fontFamily: "Figtree-W500" },
  rule: { width: 1, height: 26 },
  act: { width: 44, height: HEIGHT, alignItems: "center", justifyContent: "center" },
  last: { width: 50, paddingRight: 6 },
  dot: { position: "absolute", right: 7, top: 14 },
});

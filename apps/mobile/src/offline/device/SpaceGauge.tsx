import { memo } from "react";
import { StyleSheet, View } from "react-native";
import Animated from "react-native-reanimated";
import { Image } from "expo-image";
import { useTranslation } from "react-i18next";
import type { OfflineDeviceView } from "@tentacle-tv/core/generated/OfflineDeviceView";
import type { OfflineReadyRow } from "@tentacle-tv/core/generated/OfflineReadyRow";
import { Txt, useKitSize, useSkin } from "@/kit";
import { posterOf } from "../parts/localArt";

/** Sous cette part, un titre se perdrait : il se range avec les autres petits. */
const SMALLEST = 0.015;
/** En dessous de cette part de l'appareil, les titres ne se découpent plus : ce ne serait que des cheveux. */
const SPLIT_FROM = 0.12;
const LEAST = 0.03;
/** Ce que la place libre prend toujours de la barre : elle se voit, même sur un appareil presque plein. */
const TITLES_AT_MOST = 0.86;

/** La place : chaque titre y met les couleurs de son affiche, au prorata de ce qu'il pèse ; le reste est libre. */
export const SpaceGauge = memo(function SpaceGauge({ view }: { view: OfflineDeviceView }) {
  const { t } = useTranslation("offline");
  const { styles } = useSkin();
  const { pad } = useKitSize();
  const taken = TITLES_AT_MOST * (view.usedShare ?? 0.5);
  // Presque rien de pris : une seule bande, assez large pour se voir, aux couleurs du plus gros.
  const lump = taken < SPLIT_FROM;
  const shown = lump
    ? [...view.ready].sort((one, other) => other.share - one.share).slice(0, 1).map((row) => ({ row, width: Math.max(taken, LEAST) }))
    : view.ready.filter((row) => row.share >= SMALLEST).map((row) => ({ row, width: row.share * taken }));
  return (
    <View style={st.block}>
      {shown.length > 0 ? (
        <Animated.View accessibilityElementsHidden importantForAccessibility="no-hide-descendants" style={[st.bar, { height: pad ? 44 : 34 }, styles.fill.fill]}>
          {shown.map(({ row, width }) => <Strip key={row.key} row={row} width={width} />)}
        </Animated.View>
      ) : null}
      <View style={st.words}>
        <Txt kind="metaStrong" num>{t("spaceForTitles", { size: view.usedText })}</Txt>
        {view.freeText ? <Txt kind="meta" tone="ink2" num>{t("spaceFree", { size: view.freeText })}</Txt> : null}
      </View>
    </View>
  );
});

/** Les couleurs d'une affiche : l'affiche même, étirée et fondue. */
function Strip({ row, width }: { row: OfflineReadyRow; width: number }) {
  const poster = posterOf(row.itemId);
  return (
    <View style={[st.strip, { width: `${width * 100}%` }]}>
      {poster ? <Image source={poster} style={st.colors} contentFit="cover" blurRadius={24} accessible={false} /> : null}
    </View>
  );
}

const st = StyleSheet.create({
  block: { marginTop: 26 },
  bar: { flexDirection: "row", borderRadius: 12, overflow: "hidden" },
  // Un cheveu entre deux titres : deux affiches de même ton ne se confondent pas.
  strip: { marginRight: 1.5, overflow: "hidden" },
  // Le flou pâlit les bords : l'image déborde de sa bande.
  colors: { position: "absolute", left: -24, right: -24, top: -24, bottom: -24 },
  words: { flexDirection: "row", justifyContent: "space-between", flexWrap: "wrap", gap: 8, marginTop: 9 },
});

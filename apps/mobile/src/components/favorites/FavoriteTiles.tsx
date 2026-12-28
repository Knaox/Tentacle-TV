/** Les deux tuiles de Mes favoris : ce qu'on a commencé, ce qu'on n'a pas encore vu. Elles comptent, et elles filtrent. */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { Image } from "expo-image";
import Animated from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import type { TitleTile } from "@tentacle-tv/core/generated/TitleTile";
import { DarkSkin, Icon, Press, Ring, SkinFade, Title, Txt, useKitSize, useSkin } from "@/kit";
import { useCounts } from "@/hooks/useCounts";

interface FavoriteTilesProps {
  resume: { count: number; tile?: TitleTile };
  unseen: { count: number; tile?: TitleTile };
  status: string | null;
  onStatus: (status: string | null) => void;
}

export const FavoriteTiles = memo(function FavoriteTiles({ resume, unseen, status, onStatus }: FavoriteTilesProps) {
  const { t } = useTranslation("favorites");
  const { pad } = useKitSize();
  const tap = (key: string) => () => onStatus(status === key ? null : key);
  if (resume.count === 0 && unseen.count === 0) return null;
  // Seule sur une tablette, une tuile ne traverse pas toute la page.
  const alone = pad && (resume.count === 0 || unseen.count === 0);
  return (
    <DarkSkin>
      <View style={[st.row, { gap: pad ? 14 : 10 }, alone && st.alone]}>
        {resume.count > 0 ? <Tile share={pad ? 1.6 : 1.35} name={t("statResume")} {...resume} on={status === "IsResumable"} onPress={tap("IsResumable")} /> : null}
        {unseen.count > 0 ? <Tile share={1} name={t("statUnplayed")} {...unseen} on={status === "IsUnplayed"} onPress={tap("IsUnplayed")} /> : null}
      </View>
    </DarkSkin>
  );
});

function Tile({ share, name, count, tile, on, onPress }: { share: number; name: string; count: number; tile?: TitleTile; on: boolean; onPress: () => void }) {
  const { t } = useTranslation("library");
  const { counted } = useCounts();
  const { styles } = useSkin();
  const { pad } = useKitSize();
  const said = count === 1 && tile ? tile.title : t("titles", counted(count));
  const picture = tile?.wide ?? tile?.poster;
  return (
    <Press role="switch" state={{ checked: on }} label={`${name}, ${said}`} onPress={onPress} style={{ flex: share }}>
      <Animated.View style={[st.tile, { height: pad ? 250 : 190 }, styles.fill.stage]}>
        {picture ? <Image source={picture} style={StyleSheet.absoluteFill} contentFit="cover" contentPosition="top" transition={180} accessible={false} /> : null}
        <SkinFade role="stage" at={AT} alphas={VEIL} style={StyleSheet.absoluteFill} />
        <View style={st.words}>
          <Title size="section" lines={2}>{name}</Title>
          <Txt kind="note" tone="ink2" lines={1} num>{said}</Txt>
        </View>
        {on ? <Animated.View style={[st.check, styles.fill.key]}><Icon name="check-bold" size={14} tone="onKey" /></Animated.View> : null}
      </Animated.View>
      {on ? <Ring radius={22} /> : null}
    </Press>
  );
}

// Le voile commence tout en haut, à peine : sur une image blanche, parti du milieu, il la coupait en deux.
const AT = [0, 0.24, 0.46, 0.66, 0.84, 1] as const;
const VEIL = [0.03, 0.12, 0.34, 0.66, 0.92, 1] as const;

const st = StyleSheet.create({
  row: { flexDirection: "row" },
  alone: { maxWidth: 520 },
  tile: { borderRadius: 22, overflow: "hidden", borderCurve: "continuous" },
  words: { position: "absolute", left: 16, right: 16, bottom: 14, gap: 3 },
  check: { position: "absolute", right: 12, top: 12, width: 28, height: 28, borderRadius: 14, alignItems: "center", justifyContent: "center" },
});

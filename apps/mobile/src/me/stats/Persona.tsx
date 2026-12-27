import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { Icon, Title, Txt, useKitSize, type IconName } from "@/kit";
import { Block } from "./parts";
import type { StatsView } from "./useStats";
import { useStatsFormat } from "./useStatsFormat";

const ICONS: Readonly<Record<string, IconName>> = {
  nightOwl: "moon-regular", earlyBird: "sun-regular", weekend: "calendar_blank-regular", binger: "lightning-regular", regular: "repeat-regular", cinephile: "film_slate-regular",
  seriesAddict: "television-regular", animeFan: "sparkle-regular", loyal: "heart-regular", explorer: "compass-regular", vintage: "hourglass-regular", polyglot: "translate-regular", worldly: "globe-regular",
};

/** Votre profil de spectateur : le genre de prédilection, puis trois traits au plus, chacun avec le chiffre qui le justifie. */
export const Persona = memo(function Persona({ view: { page } }: { view: StatsView }) {
  const f = useStatsFormat();
  const { pad } = useKitSize();
  const genre = page.genres[0];
  const traits = [
    ...(genre ? [{ key: "genre", icon: "film_strip-regular" as IconName, title: genre.label, detail: `${f.t("favoriteGenre")}, ${f.t("favoriteGenreDetail", { share: genre.percent })}` }] : []),
    ...page.badges.map((badge) => ({
      key: badge.key, icon: ICONS[badge.key] ?? "star-regular" as IconName, title: f.t(`badge_${badge.key}`),
      detail: f.t(`badgeDetail_${badge.key}`, { share: badge.share, count: badge.count, label: badge.label, duration: badge.duration }),
    })),
  ];
  if (traits.length === 0) return null;
  return (
    <Block title={f.t("personaTitle")} note={f.t("personaHint")}>
      <View style={st.grid}>
        {traits.map(({ key, icon, title, detail }) => (
          <View key={key} accessible accessibilityLabel={`${title}. ${detail}`} style={[st.trait, pad && st.half]}>
            <Icon name={icon} size={24} tone="key" />
            <View style={st.words}><Title size="item">{title}</Title><Txt kind="note" tone="ink2">{detail}</Txt></View>
          </View>
        ))}
      </View>
    </Block>
  );
});

const st = StyleSheet.create({ grid: { flexDirection: "row", flexWrap: "wrap", columnGap: 28, rowGap: 18 }, trait: { flexDirection: "row", gap: 14, width: "100%" }, half: { width: "46%" }, words: { flex: 1, gap: 2 } });

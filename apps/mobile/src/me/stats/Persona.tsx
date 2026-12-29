import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { SheetTrait } from "@tentacle-tv/core/generated/SheetTrait";
import { Icon, Title, Txt, useKitSize, type IconName } from "@/kit";
import { useSay } from "@/utils/said";
import { Block } from "./parts";

const ICONS: Readonly<Record<string, IconName>> = {
  genre: "film_strip-regular",
  nightOwl: "moon-regular", earlyBird: "sun-regular", weekend: "calendar_blank-regular", binger: "lightning-regular", regular: "repeat-regular", cinephile: "film_slate-regular",
  seriesAddict: "television-regular", animeFan: "sparkle-regular", loyal: "heart-regular", explorer: "compass-regular", vintage: "hourglass-regular", polyglot: "translate-regular", worldly: "globe-regular",
};

/** Votre profil de spectateur : le genre de prédilection, puis trois traits au plus, chacun avec le chiffre qui le justifie. */
export const Persona = memo(function Persona({ traits }: { traits: readonly SheetTrait[] }) {
  const { t } = useTranslation("stats");
  const { say, sayAll } = useSay();
  const { pad } = useKitSize();
  if (traits.length === 0) return null;
  return (
    <Block title={t("personaTitle")} note={t("personaHint")}>
      <View style={st.grid}>
        {traits.map((trait) => {
          const title = say(trait.title);
          const detail = sayAll(trait.detail, ", ");
          return (
            <View key={trait.key} accessible accessibilityLabel={`${title}. ${detail}`} style={[st.trait, pad && st.half]}>
              <Icon name={ICONS[trait.key] ?? "star-regular"} size={24} tone="key" />
              <View style={st.words}><Title size="item">{title}</Title><Txt kind="note" tone="ink2">{detail}</Txt></View>
            </View>
          );
        })}
      </View>
    </Block>
  );
});

const st = StyleSheet.create({ grid: { flexDirection: "row", flexWrap: "wrap", columnGap: 28, rowGap: 18 }, trait: { flexDirection: "row", gap: 14, width: "100%" }, half: { width: "46%" }, words: { flex: 1, gap: 2 } });

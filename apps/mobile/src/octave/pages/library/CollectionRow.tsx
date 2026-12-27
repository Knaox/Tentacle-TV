/** Octave mobile — un artiste ou une playlist en LIGNE : son image, son nom, une précision. Toute la ligne ouvre sa page. */
import { memo, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { Divider, Icon, Press, Txt } from "@/kit";
import { Origin } from "@/kit/navigation/Origin";

interface CollectionRowProps {
  title: string;
  note?: string | null;
  art: ReactNode;
  /** Avant le chevron : les personnes d'une playlist partagée. */
  aside?: ReactNode;
  /** D'où part la page : « playlist:<id> », et l'image à faire grandir. */
  origin?: string | null;
  image?: string | null;
  radius?: number;
  onPress: () => void;
  onPressIn?: () => void;
  onLongPress?: () => void;
}

export const ROW_ART = 56;

export const CollectionRow = memo(function CollectionRow({ title, note, art, aside, origin, image, radius = 11, onPress, onPressIn, onLongPress }: CollectionRowProps) {
  const { t } = useTranslation("music");
  return (
    <Press label={[title, note].filter(Boolean).join(", ")} scale={0.985} onPress={onPress} onPressIn={onPressIn} onLongPress={onLongPress} holdLabel={onLongPress ? t("listening.more") : undefined}>
      <Divider />
      <View style={st.row}>
        <Origin id={origin ?? null} image={image} radius={radius}>{art}</Origin>
        <View style={st.words}>
          <Txt kind="strong" lines={1}>{title}</Txt>
          {note ? <Txt kind="note" tone="ink3" lines={1}>{note}</Txt> : null}
        </View>
        {aside}
        <Icon name="caret_right-bold" size={13} tone="ink3" />
      </View>
    </Press>
  );
});

const st = StyleSheet.create({
  row: { minHeight: 76, flexDirection: "row", alignItems: "center", gap: 15 },
  words: { flex: 1, minWidth: 0, gap: 3 },
});

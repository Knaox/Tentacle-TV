import { memo, useState } from "react";
import { FlatList, StyleSheet, Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import { EMOJI_CATEGORIES } from "@tentacle-tv/shared";
import { Chips, Press } from "@/kit";

const CELL = 46;

/** Les emojis du bureau, par famille. Le tiroir reste ouvert : on enchaîne les réactions. */
export const EmojiTray = memo(function EmojiTray({ onPick }: { onPick: (emoji: string) => void }) {
  const { t } = useTranslation("watchTogether");
  const [family, setFamily] = useState(EMOJI_CATEGORIES[0]?.id ?? "");
  const [columns, setColumns] = useState(0);
  const emojis = EMOJI_CATEGORIES.find((one) => one.id === family)?.emojis ?? [];
  return (
    <View style={st.tray} onLayout={(event) => setColumns(Math.max(5, Math.floor(event.nativeEvent.layout.width / CELL)))}>
      <Chips options={EMOJI_CATEGORIES.map((one) => ({ key: one.id, label: t(one.labelKey) }))} value={family} onChange={setFamily} label={t("pickerTabEmojis")} />
      {columns > 0 ? (
        <FlatList
          key={`${family}${columns}`} data={emojis} numColumns={columns} keyExtractor={(emoji) => emoji} keyboardShouldPersistTaps="handled" showsVerticalScrollIndicator={false}
          renderItem={({ item }) => (
            <Press label={item} onPress={() => onPick(item)} scale={0.8} style={[st.cell, { width: `${100 / columns}%` }]}>
              <Text allowFontScaling={false} style={st.emoji}>{item}</Text>
            </Press>
          )}
        />
      ) : null}
    </View>
  );
});

const st = StyleSheet.create({
  tray: { height: 204, gap: 4 },
  cell: { height: CELL, alignItems: "center", justifyContent: "center" },
  emoji: { fontSize: 27, lineHeight: 34 },
});

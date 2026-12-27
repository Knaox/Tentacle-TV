import { memo, useEffect, useState } from "react";
import { FlatList, StyleSheet, View } from "react-native";
import { Image } from "expo-image";
import { useTranslation } from "react-i18next";
import type { WtGifItem } from "@tentacle-tv/core/generated/WtGifItem";
import type { WtGifsPayload } from "@tentacle-tv/core/generated/WtGifsPayload";
import { EmptyLine, Press, SearchField, Spinner, Txt } from "@/kit";
import { askRoom } from "../session/roomDoor";

/** La recherche attend que le doigt se taise. */
const TYPING_MS = 350;

/** Les GIF : ceux du moment, ou une recherche. Le tiroir reste ouvert : on enchaîne. */
export const GifTray = memo(function GifTray({ onPick }: { onPick: (gif: WtGifItem) => void }) {
  const { t, i18n } = useTranslation("watchTogether");
  const [query, setQuery] = useState("");
  const [found, setFound] = useState<WtGifsPayload | null>(null);
  const { language } = i18n;
  useEffect(() => {
    let here = true;
    const timer = setTimeout(() => {
      void askRoom({ type: "chatGifs", query, language }).then((reply) => {
        if (here) setFound(reply.ok ? reply.data : { configured: true, results: [], error: true });
      });
    }, query ? TYPING_MS : 0);
    return () => { here = false; clearTimeout(timer); };
  }, [query, language]);
  const nothing = found === null ? null : !found.configured ? t("gifNotConfigured") : found.error ? t("gifError") : found.results.length === 0 ? t("gifNoResults") : null;
  return (
    <View style={st.tray}>
      {found?.configured === false ? null : <SearchField value={query} onChange={setQuery} placeholder={t("gifSearchPlaceholder")} clearLabel={t("common:clearSearch")} disableFullscreenUI />}
      {found === null ? <View style={st.wait}><Spinner tone="ink3" /></View> : nothing ? <EmptyLine title={nothing} /> : (
        <FlatList
          horizontal data={found.results} keyExtractor={(gif) => gif.id} keyboardShouldPersistTaps="handled" showsHorizontalScrollIndicator={false}
          contentContainerStyle={st.rail} style={st.list}
          renderItem={({ item }) => (
            <Press label={t("gifSendAria")} onPress={() => onPick(item)}>
              <Image source={{ uri: item.url }} style={[st.gif, { width: Math.round(HEIGHT * Math.min(1.8, Math.max(0.6, item.w / Math.max(1, item.h)))) }]} contentFit="cover" />
            </Press>
          )}
        />
      )}
      {found?.configured ? <Txt kind="cardNote" tone="ink3">{t("gifAttribution")}</Txt> : null}
    </View>
  );
});

const HEIGHT = 116;

const st = StyleSheet.create({
  tray: { gap: 10, paddingBottom: 4 },
  wait: { height: HEIGHT, alignItems: "center", justifyContent: "center" },
  list: { height: HEIGHT, flexGrow: 0 },
  rail: { gap: 8 },
  gif: { height: HEIGHT, borderRadius: 14 },
});

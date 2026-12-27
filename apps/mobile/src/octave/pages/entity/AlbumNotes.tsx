/** Octave mobile — les notes d'un album importé, telles que sa source les donne ; ses liens s'ouvrent dans le navigateur. */
import { memo } from "react";
import { Linking, StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { useAlbumNotes } from "@tentacle-tv/api-client";
import type { MusicAlbum } from "@tentacle-tv/shared/music";
import { Section, Txt } from "@/kit";

export const AlbumNotes = memo(function AlbumNotes({ album }: { album: Pick<MusicAlbum, "description"> }) {
  const { t } = useTranslation("music");
  const lines = useAlbumNotes(album);
  if (lines.length === 0) return null;
  return (
    <Section title={t("album.notes")}>
      <View style={st.lines}>
        {lines.map((line, i) => (
          <Txt key={i} tone="ink2">
            {line.map((segment, j) => (segment.kind === "link"
              ? <Txt key={j} tone="key" accessibilityRole="link" onPress={() => void Linking.openURL(segment.url).catch(() => undefined)}>{segment.text}</Txt>
              : segment.text))}
          </Txt>
        ))}
      </View>
    </Section>
  );
});

const st = StyleSheet.create({ lines: { gap: 6 } });

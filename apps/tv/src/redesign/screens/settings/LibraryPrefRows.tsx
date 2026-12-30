import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import { ListRow } from "../../list/ListRow";
import { useSkin } from "../../skin/SkinProvider";
import { text } from "../../theme/tokens";
import type { LibraryPrefModel, LibrarySettingKey } from "./settingsTypes";

/**
 * Les pistes par défaut d'UNE bibliothèque : son nom, puis une ligne par
 * réglage, qui dit où il en est (« Audio — Japonais ») ; OK ouvre la liste de
 * choix. « Réinitialiser » ne paraît que si une préférence existe.
 * Branchement : `useLibraries`, `useLibraryPreferences`,
 * `useSetLibraryPreference`, `useDeleteLibraryPreference`.
 */

const KEYS: LibrarySettingKey[] = ["audio", "subtitleMode", "subtitles"];

/** Clé i18n (`preferences`) du nom de chaque réglage. */
const LABEL_KEYS: Record<LibrarySettingKey, string> = {
  audio: "audio",
  subtitleMode: "subtitleMode",
  subtitles: "subtitles",
};

export const LibraryPrefRows = memo(function LibraryPrefRows({ library, focusPrefix, onOpen, onReset }: {
  library: LibraryPrefModel;
  /** Préfixe des clés de focus (`settings:lib:0`). */
  focusPrefix: string;
  onOpen?: (key: LibrarySettingKey) => void;
  onReset?: () => void;
}) {
  const { t } = useTranslation("preferences");
  const skin = useSkin();
  return (
    <View>
      <Text style={[text.d3, styles.name, { color: skin.ink }]} numberOfLines={1}>{library.name}</Text>
      {KEYS.map((key) => (
        <ListRow
          key={key}
          title={t(LABEL_KEYS[key])}
          value={library.values[key]}
          chevron
          focusKey={`${focusPrefix}:${key}`}
          onPress={onOpen ? () => onOpen(key) : undefined}
        />
      ))}
      {library.customized ? <ListRow icon="replay" title={t("reset")} focusKey={`${focusPrefix}:reset`} onPress={onReset} /> : null}
    </View>
  );
});

const styles = StyleSheet.create({
  name: { marginHorizontal: 26, marginTop: 22, marginBottom: 6 },
});

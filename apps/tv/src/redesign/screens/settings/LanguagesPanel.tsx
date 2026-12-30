import { memo } from "react";
import { useTranslation } from "react-i18next";
import { ListRow } from "../../list/ListRow";
import { settingChoices, type ChoiceSource } from "./settingsChoices";
import { GroupTitle, PanelBody, PanelTitle, ValueRow } from "./settingsParts";
import type { LibrarySettingKey, SettingKey } from "./settingsTypes";

/**
 * Langues : celle de l'interface, puis les pistes par défaut de chaque
 * bibliothèque — audio, sous-titres, mode. En dernier, quand une bibliothèque a
 * des choix à elle, de quoi les oublier (le volet dit lesquelles).
 */
const KEYS: readonly LibrarySettingKey[] = ["audio", "subtitles", "subtitleMode"];

export const LanguagesPanel = memo(function LanguagesPanel({ source, onOpen, onOpenLibrary }: {
  source: ChoiceSource;
  onOpen?: (setting: SettingKey) => void;
  onOpenLibrary?: (libraryId: string, key: LibrarySettingKey) => void;
}) {
  const { t } = useTranslation("settingsTv");
  const { libraries } = source.playback;
  return (
    <PanelBody>
      <PanelTitle title={t("tabs.languages")} />
      <ValueRow setting="language" title={t("languages.interface")} list={settingChoices("language", source, t)} onOpen={onOpen} />
      {libraries.map((library, index) => (
        <LibraryTracks key={library.id} index={index} id={library.id} name={library.name} values={library.values} onOpen={onOpenLibrary} />
      ))}
      {libraries.some((library) => library.customized) ? (
        <ListRow
          focusKey="settings:languageReset"
          title={t("languages.reset")}
          note={t("languages.resetNote")}
          chevron
          onPress={onOpen ? () => onOpen("languageReset") : undefined}
        />
      ) : null}
    </PanelBody>
  );
});

const LibraryTracks = memo(function LibraryTracks({ index, id, name, values, onOpen }: {
  index: number;
  id: string;
  name: string;
  values: Record<LibrarySettingKey, string>;
  onOpen?: (libraryId: string, key: LibrarySettingKey) => void;
}) {
  const { t } = useTranslation("settingsTv");
  return (
    <>
      <GroupTitle title={name} />
      {KEYS.map((key) => (
        <ListRow
          key={key}
          focusKey={`settings:lib:${index}:${key}`}
          title={t(`languages.${key}`)}
          value={values[key]}
          accessibilityLabel={`${name}, ${t(`languages.${key}`)}, ${values[key]}`}
          onPress={onOpen ? () => onOpen(id, key) : undefined}
        />
      ))}
    </>
  );
});

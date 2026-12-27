/** Octave mobile — importer une sortie : son lien, ou des fichiers du téléphone. Un seul des deux à la fois. */
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { RELEASE_FILES_PER_JOB, recognizeReleaseUrl, type ReleaseSource } from "@tentacle-tv/shared/music";
import { Button, Field, Txt } from "@/kit";
import { PickedFiles } from "./PickedFiles";
import type { PhonePick } from "./phoneReleaseFiles";

interface Props {
  sources: readonly ReleaseSource[];
  link: string;
  onLink: (value: string) => void;
  picked: PhonePick | null;
  onPick: () => void;
  onClear: () => void;
  onImportLink: (url: string) => void;
  onImportFiles: () => void;
}

export function ReleaseFormView({ sources, link, onLink, picked, onPick, onClear, onImportLink, onImportFiles }: Props) {
  const { t } = useTranslation("musicReleases");
  const typed = link.trim();
  const recognized = typed ? recognizeReleaseUrl(link) : null;
  const files = picked?.files ?? [];
  return (
    <View style={st.form}>
      <Txt tone="ink2">{t("intro")}</Txt>
      {sources.includes("bandcamp") ? (
        <Field
          label={t("linkLabel")} value={link} onChange={onLink} editable={files.length === 0} autoCorrect={false} autoCapitalize="none" keyboardType="url" placeholder={t("linkPlaceholder")}
          help={recognized ? t(recognized.kind === "album" ? "linkRecognizedAlbum" : "linkRecognizedTrack") : undefined} error={typed && !recognized ? t("linkUnknown") : null}
        />
      ) : null}
      {sources.includes("files") ? (
        <View style={st.group}>
          <Txt kind="chip" tone="ink2">{t("filesTitle")}</Txt>
          <PickedFiles files={files} choose={t("chooseOnPhone")} change={t("clear")} said={(count, size) => t("selected", { count, size })} onChoose={onPick} onClear={onClear} />
          <Txt kind="note" tone="ink3">{t("filesHint")}</Txt>
          {picked && picked.covers > 0 ? <Txt kind="note" tone="ink3">{t("coverNote")}</Txt> : null}
          {picked && picked.ignored > 0 ? <Txt kind="note" tone="warn">{t("ignored", { count: picked.ignored })}</Txt> : null}
          {picked?.truncated ? <Txt kind="note" tone="warn">{t("tooMany", { max: RELEASE_FILES_PER_JOB })}</Txt> : null}
        </View>
      ) : null}
      <Button kind="action" size="big" wide disabled={!files.length && !recognized} onPress={() => (files.length ? onImportFiles() : recognized ? onImportLink(recognized.url) : undefined)}>
        {t(files.length ? "importFiles" : "importLink")}
      </Button>
    </View>
  );
}

const st = StyleSheet.create({ form: { gap: 18 }, group: { gap: 8 } });

/** Octave mobile — importer une sortie : son lien, ou des fichiers du téléphone. Un seul des deux à la fois. */
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { OctaveReleaseLot } from "@tentacle-tv/core/generated/octave/OctaveReleaseLot";
import { Button, Field, Txt } from "@/kit";
import { PickedFiles } from "./PickedFiles";
import { useReleaseLink } from "./useReleases";

interface Props {
  sources: readonly string[];
  link: string;
  onLink: (value: string) => void;
  picked: OctaveReleaseLot | null;
  onPick: () => void;
  onClear: () => void;
  onImportLink: (url: string) => void;
  onImportFiles: () => void;
}

export function ReleaseFormView({ sources, link, onLink, picked, onPick, onClear, onImportLink, onImportFiles }: Props) {
  const { t } = useTranslation("musicReleases");
  // `undefined` : le moteur lit encore ce qui vient d'être tapé ; ni reconnu, ni refusé.
  const recognized = useReleaseLink(link);
  const files = picked?.files ?? [];
  return (
    <View style={st.form}>
      <Txt tone="ink2">{t("intro")}</Txt>
      {sources.includes("bandcamp") ? (
        <Field
          label={t("linkLabel")} value={link} onChange={onLink} editable={files.length === 0} autoCorrect={false} autoCapitalize="none" keyboardType="url" placeholder={t("linkPlaceholder")}
          help={recognized ? t(recognized.kind === "album" ? "linkRecognizedAlbum" : "linkRecognizedTrack") : undefined} error={link.trim() && recognized === null ? t("linkUnknown") : null}
        />
      ) : null}
      {sources.includes("files") ? (
        <View style={st.group}>
          <Txt kind="chip" tone="ink2">{t("filesTitle")}</Txt>
          <PickedFiles lot={picked} choose={t("chooseOnPhone")} change={t("clear")} said={(count, size) => t("selected", { count, size })} onChoose={onPick} onClear={onClear} />
          <Txt kind="note" tone="ink3">{t("filesHint")}</Txt>
          {picked && picked.covers > 0 ? <Txt kind="note" tone="ink3">{t("coverNote")}</Txt> : null}
          {picked && picked.ignored > 0 ? <Txt kind="note" tone="warn">{t("ignored", { count: picked.ignored })}</Txt> : null}
          {picked?.truncated ? <Txt kind="note" tone="warn">{t("tooMany", { max: picked.max })}</Txt> : null}
        </View>
      ) : null}
      <Button kind="action" size="big" wide disabled={!files.length && !recognized} onPress={() => (files.length ? onImportFiles() : recognized ? onImportLink(recognized.url) : undefined)}>
        {t(files.length ? "importFiles" : "importLink")}
      </Button>
    </View>
  );
}

const st = StyleSheet.create({ form: { gap: 18 }, group: { gap: 8 } });

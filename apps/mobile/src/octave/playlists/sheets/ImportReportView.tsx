/** Octave mobile — ce qu'un import a retrouvé : dans la bibliothèque, ailleurs, et ce qui manque, titre par titre. */
import { memo, useMemo, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { ImportSummary } from "@tentacle-tv/api-client";
import { importReport, type ImportReportPart } from "@tentacle-tv/shared/octave";
import { Button, Icon, Panel, Row, Txt, type IconName } from "@/kit";

const PART_ICON: Record<ImportReportPart, IconName> = { library: "books-regular", imported: "upload_simple-regular", cloud: "cloud-regular" };

export const ImportReportView = memo(function ImportReportView({ summary }: { summary: ImportSummary }) {
  const { t } = useTranslation("musicImport");
  const report = useMemo(() => importReport(summary), [summary]);
  const [open, setOpen] = useState(false);
  const lines = [
    ...report.parts.map(({ part, count }) => ({ key: part as string, icon: PART_ICON[part], text: t(`report.part.${part}`, { count }) })),
    ...(report.missing.length > 0 ? [{ key: "missing", icon: "prohibit-regular" as const, text: t("report.skipped", { count: report.missing.length }) }] : []),
  ];
  return (
    <View style={st.stack}>
      <Txt kind="strong" num accessibilityLiveRegion="polite">{t("report.kept", { kept: report.kept, count: report.total })}</Txt>
      {lines.map(({ key, icon, text }) => <View key={key} style={st.line}><Icon name={icon} size={18} tone="ink3" /><Txt tone="ink2" style={st.words}>{text}</Txt></View>)}
      {summary.truncated ? <Txt kind="note" tone="ink3">{t("truncated")}</Txt> : null}
      {report.folded ? <Button size="small" icon={open ? "caret_up-regular" : "caret_down-regular"} onPress={() => setOpen((was) => !was)}>{t(open ? "report.hide" : "report.show")}</Button> : null}
      {(open || !report.folded) && report.missing.length > 0 ? (
        <Panel>
          {report.listed.map((track) => (
            <Row key={track.index} title={[track.title, track.artists.join(", ")].filter(Boolean).join(" · ")} note={t(`report.reason.${track.reason}`)} left={<Txt kind="note" tone="ink3" num style={st.rank}>{String(track.index + 1)}</Txt>} />
          ))}
          {report.unlisted > 0 ? <Txt kind="note" tone="ink3" style={st.more}>{t("report.more", { count: report.unlisted })}</Txt> : null}
        </Panel>
      ) : null}
    </View>
  );
});

const st = StyleSheet.create({
  stack: { gap: 10 },
  line: { flexDirection: "row", alignItems: "center", gap: 12 },
  words: { flex: 1 },
  rank: { width: 28 },
  more: { paddingVertical: 12 },
});

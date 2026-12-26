import { memo, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { TFunction } from "i18next";
import { useCoreGesture, useCoreQuery } from "@tentacle-tv/api-client";
import type { ExtSeasonPickLabel } from "@tentacle-tv/core/generated/ExtSeasonPickLabel";
import type { ExtSeasonPickRow } from "@tentacle-tv/core/generated/ExtSeasonPickRow";
import { Button, Icon, Press, Tag, Title, Txt } from "@/kit";
import { toast } from "@/kit/shell";
import { haptic } from "@/utils/haptics";

type Words = TFunction<["requests", "titleMobile", "cards"]>;

/** « Saison 2 », « Saisons 1–4 et 6 » : le moteur dit quoi, les mots sont ceux de l'app. */
function labelText(label: ExtSeasonPickLabel, t: Words): string {
  if (label.kind === "name") return label.text;
  if (label.kind === "number") return label.number === 0 ? t("seasonSpecials") : t("seasonFallback", { number: label.number });
  const { parts, count } = label;
  const list = parts.length > 1 ? `${parts.slice(0, -1).join(", ")} ${t("and")} ${parts[parts.length - 1]}` : parts.join("");
  return t("seasons", { count, list });
}

const MESSAGES = { failed: "seasonsFailed", loading: "seasonsLoading", nothing: "seasonsNone" } as const;

interface SeasonPickBodyProps {
  /** « tv:1399 ». */
  titleKey: string;
  name: string;
  /** La série dans la bibliothèque, quand elle y est : ses saisons ne se cochent pas. */
  seriesId?: string;
  onDone: () => void;
}

/** CHOISIR LES SAISONS à demander : celles qu'on a le disent, celles déjà demandées leur état, les autres se cochent. */
export const SeasonPickBody = memo(function SeasonPickBody({ titleKey, name, seriesId, onDone }: SeasonPickBodyProps) {
  const { t, i18n } = useTranslation(["requests", "titleMobile", "cards"]);
  const lang = i18n.language.slice(0, 2);
  const [checked, setChecked] = useState<number[]>([]);
  const sheet = useCoreQuery({ domain: "extensions", type: "titleSeasonSheet", key: titleKey, lang, ...(seriesId ? { seriesId } : {}) });
  const failed = sheet.status === "refused" || (sheet.data !== undefined && sheet.data.answer === null);
  const { data: pick } = useCoreQuery({
    domain: "extensions", type: "seasonPick", answer: sheet.data?.answer ?? null, failed, checked, library: sheet.data?.library ?? [],
  });
  const failure = () => toast({ text: t("cards:requestFailed"), icon: "warning_circle-bold" });
  const send = useCoreGesture({
    ask: (seasons: number[]) => ({ domain: "extensions", type: "titleRequest", key: titleKey, lang, seasons }) as const,
    done: (outcome) => {
      if (outcome?.kind !== "done" || !outcome.ok) { toast({ text: (outcome?.kind === "done" && outcome.message) || t("cards:requestFailed"), icon: "warning_circle-bold" }); return; }
      toast({ text: outcome.message ?? t("cards:requestSent"), icon: "check-bold" });
      onDone();
    },
    refused: failure,
  });
  const toggle = (number: number) => {
    haptic("select");
    setChecked((now) => (now.includes(number) ? now.filter((one) => one !== number) : [...now, number]));
  };
  const chosen = pick?.chosen ?? [];
  return (
    <>
      <Title size="card" lines={3}>{name}</Title>
      <Txt tone="ink3" style={st.hint}>{pick?.message ? t(MESSAGES[pick.message]) : t("titleMobile:seasonsHint")}</Txt>
      {pick?.rows?.map((row) => <SeasonLine key={`${row.label.kind}${row.number}`} row={row} words={t} onPress={toggle} />)}
      <Button kind="action" icon="plus-bold" wide disabled={chosen.length === 0} busy={send.pending} onPress={() => void send.run(chosen)} style={st.send}>
        {chosen.length > 0 ? t("seasonsSubmit", { count: chosen.length }) : t("seasonsSubmitIdle")}
      </Button>
    </>
  );
});

function SeasonLine({ row, words: t, onPress }: { row: ExtSeasonPickRow; words: Words; onPress: (number: number) => void }) {
  const title = labelText(row.label, t);
  const note = row.episodes ? t("seasonEpisodes", { count: row.episodes }) : undefined;
  const status = row.status;
  const said = status ? (status.kind === "inLibrary" ? t("seasonInLibrary") : status.label) : null;
  const tone = status?.kind === "stated" && status.tone === "pending" ? "warn" : "ok";
  const words = (
    <View style={st.words}>
      <Txt kind="row" tone={status ? "ink3" : "ink"}>{title}</Txt>
      {note ? <Txt kind="note" tone="ink3">{note}</Txt> : null}
    </View>
  );
  if (status) return <View accessible accessibilityLabel={[title, note, said].filter(Boolean).join(", ")} style={st.line}>{words}{said ? <Tag tone={tone}>{said}</Tag> : null}</View>;
  return (
    <Press role="checkbox" state={{ checked: row.selected }} label={[title, note].filter(Boolean).join(", ")} scale={0.985} onPress={() => onPress(row.number)} style={st.line}>
      {words}
      <Icon name={row.selected ? "check_circle-fill" : "check_circle-regular"} size={24} tone={row.selected ? "key" : "ink3"} />
    </Press>
  );
}

const st = StyleSheet.create({
  hint: { marginTop: 6, marginBottom: 8 },
  line: { flexDirection: "row", alignItems: "center", gap: 12, minHeight: 56, paddingVertical: 8 },
  words: { flex: 1, minWidth: 0 },
  send: { marginTop: 16 },
});

/**
 * Octave (mobile) — la carte des TRANSFERTS en tête de « Sur cet appareil » : où en est le lot, ce qu'il reste, les gestes sur la file
 * et la file elle-même. Absente quand rien ne bouge. Une coupure que le moteur relance seul se DIT (« Ça n'avance plus… ») ; un
 * serveur qui prépare les titres à son rythme dit « la suite arrive », jamais « la connexion ».
 */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { readyInWords, serverPacingOf } from "@tentacle-tv/offline-core/music";
import { Button, Icon, Panel, Progress, Title, Txt, type IconName, type TextRole } from "@/kit";
import { formatBytes } from "@/offline/formatBytes";
import { formatRate, formatTimeLeft } from "@/offline/formatTransfer";
import { pauseQueue, queueHasMoving, queueHasUserPaused, resumeQueue, retryFailed } from "./transferGestures";
import type { KeptTransferSummary } from "./transferModel";
import { TransferQueue } from "./TransferQueue";

type Say = (key: string, options?: Record<string, unknown>) => string;

/** Le temps restant, la mesure en cours, ou la pause. */
function paceText(s: KeptTransferSummary, t: Say): string | null {
  if (s.running === 0) return s.pausedByUser > 0 ? t("transfers.pausedHint") : null;
  if (s.stalled) return null;
  const time = formatTimeLeft(s.etaMs);
  if (time === null) return t("transfers.measuring");
  const rate = formatRate(s.rateBps);
  const left = s.estimated ? t("transfers.timeAbout", { time }) : time;
  return rate ? `${left}, ${rate}` : left;
}

/** « La suite arrive… », et l'heure que la file du serveur a dite quand elle est connue (« Prêt dans ~2 h »). */
function pacingText(s: KeptTransferSummary, t: Say): string {
  const { readyInMs } = serverPacingOf(s.queue, Date.now());
  if (readyInMs === null) return t("transfers.serverPacing");
  const ready = readyInWords(readyInMs);
  return `${t("transfers.serverPacing")} ${t(ready.key, { count: ready.count })}.`;
}

export const DeviceTransferCard = memo(function DeviceTransferCard({ summary }: { summary: KeptTransferSummary }) {
  const { t } = useTranslation("musicOffline");
  const { t: to } = useTranslation("offline");
  if (!summary.active) return null;
  const { queue } = summary;
  const title = summary.running > 0 ? t("transfers.title") : summary.pausedByUser > 0 ? t("transfers.titlePaused") : t("transfers.titleFailed");
  const count = t("transfers.count", { done: summary.done, total: summary.total });
  const bytes = summary.bytesTotal === null ? null : t(summary.estimated ? "transfers.bytesAbout" : "transfers.bytes", { done: formatBytes(summary.bytesDone), total: formatBytes(summary.bytesTotal) });
  const pace = paceText(summary, t);
  const moving = queueHasMoving(queue);
  return (
    <Panel loose style={st.card}>
      <View style={st.head}>
        <View style={st.grow}><Title size="item">{title}</Title></View>
        <Txt kind="strong" tone="key" num>{`${Math.floor(summary.fraction * 100)} %`}</Txt>
      </View>
      <Progress value={summary.fraction} height={6} label={`${t("transfers.progressLabel")}, ${count}`} style={st.bar} />
      <Txt kind="note" tone="ink2" num>{bytes ? `${count}, ${bytes}` : count}</Txt>
      {pace ? <Txt kind="note" tone="ink3" num>{pace}</Txt> : null}
      {summary.stalled ? (
        <Line icon={summary.serverPacing ? "clock-regular" : "wifi_slash-regular"} tone="ink2" text={summary.serverPacing ? pacingText(summary, t) : t("transfers.stalled")} />
      ) : null}
      {summary.failed > 0 ? <Line icon="warning_circle-regular" tone="bad" text={t("transfers.failed", { count: summary.failed })} /> : null}
      <View style={st.actions}>
        {moving ? <Button kind="plain" size="small" icon="pause-fill" onPress={() => pauseQueue(queue)}>{to("pauseAll")}</Button> : null}
        {!moving && queueHasUserPaused(queue) ? <Button kind="plain" size="small" icon="play-fill" onPress={() => resumeQueue(queue)}>{to("resumeAll")}</Button> : null}
        {summary.failed > 0 ? <Button kind="plain" size="small" icon="arrow_clockwise-bold" onPress={() => retryFailed(queue)}>{to("retryAll")}</Button> : null}
      </View>
      <TransferQueue queue={queue} />
    </Panel>
  );
});

function Line({ icon, tone, text }: { icon: IconName; tone: TextRole; text: string }) {
  return (
    <View style={st.line} accessibilityLiveRegion="polite">
      <Icon name={icon} size={16} tone={tone} />
      <Txt kind="note" tone={tone} style={st.grow}>{text}</Txt>
    </View>
  );
}

const st = StyleSheet.create({
  card: { marginBottom: 14, gap: 4 },
  head: { flexDirection: "row", alignItems: "center", gap: 12 },
  grow: { flex: 1, minWidth: 0 },
  bar: { marginVertical: 8 },
  line: { flexDirection: "row", alignItems: "center", gap: 8, marginTop: 4 },
  actions: { flexDirection: "row", flexWrap: "wrap", gap: 8, marginTop: 10 },
});

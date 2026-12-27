/** PARTAGER SES CHIFFRES : une page publique sans compte. On voit AVANT ce qui devient public et ce qui reste privé ; le lien naît au premier partage, et se révoque. */
import { useState } from "react";
import { Linking, StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { useCoreGesture, useCoreQuery } from "@tentacle-tv/api-client";
import { deviceTimeZone, VIEWING_STATS_PERIODS, type ViewingStatsPeriod } from "@tentacle-tv/shared";
import { useConfirm } from "@/family/page/ConfirmSheet";
import { Button, Icon, Segmented, Title, Txt } from "@/kit";
import { Sheet, SheetScroll, toast } from "@/kit/shell";
import { useServerUrl } from "@/providers/ServerUrlContext";
import { shareLink } from "@/utils/shareLink";

const PUBLIC = ["public_time", "public_profile", "public_tastes", "public_titles", "public_records", "public_loves"] as const;
const PRIVATE = ["private_hours", "private_devices", "private_dates", "private_place", "private_list"] as const;
interface MyShare { token?: string | null; period?: ViewingStatsPeriod | null }

export function ShareSheet({ visible, onClose, period: shown }: { visible: boolean; onClose: () => void; period: ViewingStatsPeriod }) {
  const { t } = useTranslation(["statsShare", "stats"]);
  const { serverUrl } = useServerUrl();
  const mine = useCoreQuery(visible ? { domain: "community", type: "statsShareMine" } as const : null).data as MyShare | undefined;
  const [draft, setDraft] = useState<ViewingStatsPeriod | null>(null);
  const { ask, sheet } = useConfirm();
  const failed = (text: string) => toast({ text, icon: "warning_circle-regular", duration: 4200 });
  const save = useCoreGesture({ ask: (period: ViewingStatsPeriod) => ({ domain: "community", type: "statsShareSave", period, timeZone: deviceTimeZone() }) });
  const revoke = useCoreGesture({ ask: () => ({ domain: "community", type: "statsShareRevoke" }), done: () => toast({ text: t("revoked") }), refused: () => failed(t("revokeError")) });
  const live = mine?.token ?? null;
  const period = draft ?? mine?.period ?? shown;
  const choose = (next: ViewingStatsPeriod) => {
    setDraft(next);
    // Un lien déjà donné suit : même adresse, autre période.
    if (live) void save.run(next).then((answer) => (answer.ok ? toast({ text: t("periodSaved", { period: t(`period_${next}`) }) }) : failed(t("periodError"))));
  };
  const linkOf = async (): Promise<string | null> => {
    const token = live ?? await save.run(period).then((answer) => (answer.ok ? (answer.data as MyShare).token ?? null : null));
    const url = token && serverUrl ? `${serverUrl.replace(/\/$/, "")}/share/${token}` : null;
    if (!url) failed(t("error"));
    return url;
  };
  const share = async () => {
    const url = await linkOf();
    if (url) await shareLink(url).catch(() => failed(t("shareFailed")));
  };
  const look = async () => { const url = await linkOf(); if (url) await Linking.openURL(url).catch(() => failed(t("shareFailed"))); };
  return (
    <>
      <Sheet visible={visible} onClose={onClose} label={t("title")}>
        <SheetScroll>
          <Title size="card">{t("title")}</Title>
          <Txt tone="ink2" style={st.lead}>{t("lead")}</Txt>
          <Segmented label={t("periodLabel")} value={period} onChange={choose} options={VIEWING_STATS_PERIODS.map((key) => ({ key, label: t(`stats:period_${key}`) }))} />
          <List title={t("publicTitle")} lines={PUBLIC.map((key) => t(key))} icon="check-bold" />
          <List title={t("privateTitle")} lines={PRIVATE.map((key) => t(key))} icon="lock-fill" />
          <View style={st.actions}>
            <Button kind="action" wide icon="share_network-regular" busy={save.pending} onPress={() => void share()}>{t("shareLink")}</Button>
            <Button wide onPress={() => void look()}>{t("preview")}</Button>
            {live ? <Button kind="quiet" wide busy={revoke.pending} onPress={() => { onClose(); ask({ title: t("revokeConfirmTitle"), text: t("revokeConfirmBody"), action: t("revokeConfirm"), run: () => revoke.run(undefined) }); }}>{t("revoke")}</Button> : null}
          </View>
        </SheetScroll>
      </Sheet>
      {sheet}
    </>
  );
}

function List({ title, lines, icon }: { title: string; lines: readonly string[]; icon: "check-bold" | "lock-fill" }) {
  return (
    <View style={st.list} accessible accessibilityLabel={`${title} : ${lines.join(", ")}`}>
      <Txt kind="strong">{title}</Txt>
      {lines.map((line) => <View key={line} style={st.line}><Icon name={icon} size={13} tone={icon === "check-bold" ? "key" : "ink3"} style={st.mark} /><Txt kind="note" tone="ink2" style={st.grow}>{line}</Txt></View>)}
    </View>
  );
}

const st = StyleSheet.create({
  lead: { marginTop: 10, marginBottom: 16 },
  list: { marginTop: 20, gap: 7 },
  line: { flexDirection: "row", gap: 9 },
  mark: { marginTop: 3 },
  grow: { flex: 1 },
  actions: { marginTop: 24, gap: 8 },
});

/** INVITATIONS (administrateur) : une clé ouvre un compte sur le serveur. En faire une, partager celles qui valent encore. */
import { useCallback, useState } from "react";
import { Share, StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { useCoreGesture, useCoreQuery } from "@tentacle-tv/api-client";
import type { AdminInviteRow } from "@tentacle-tv/core/generated/AdminInviteRow";
import { Bone, Button, Caption, EmptyLine, Message, Panel, RoundButton, Row, Segmented, Tag, Title, Txt } from "@/kit";
import { haptic } from "@/utils/haptics";
import { MePage } from "../parts/Page";
import { useRefused } from "../parts/useRefused";

/** Au plus cinquante comptes d'une même clé depuis un téléphone ; au-delà, l'administration du bureau. */
const MOST = 50;
const DAYS = ["1", "3", "7"] as const;

export function InvitesScreen() {
  const { t, i18n } = useTranslation(["adminInvites", "profile", "settingsMobile"]);
  const locale = i18n.language;
  const tzOffsetMinutes = -new Date().getTimezoneOffset();
  const page = useCoreQuery({ domain: "admin", type: "invitesPage", locale, tzOffsetMinutes } as const);
  const [uses, setUses] = useState(1);
  const [days, setDays] = useState<(typeof DAYS)[number]>("3");
  const share = useCallback((url: string) => void Share.share({ message: t("profile:shareInviteMessage", { url }) }), [t]);
  const { run, pending } = useCoreGesture({
    ask: () => ({ domain: "admin", type: "inviteCreate", maxUses: uses, expiresInHours: Number(days) * 24, locale, tzOffsetMinutes }),
    // Une clé neuve ne sert qu'envoyée : la feuille de partage s'ouvre d'elle-même.
    done: (made) => { haptic("success"); share(made.url); },
    refused: useRefused(),
  });
  const rows = page.data?.rows ?? [];
  const live = rows.filter((row) => row.card.status === "active");
  const past = rows.filter((row) => row.card.status !== "active");
  return (
    <MePage title={t("title")} lead={t("settingsMobile:me.invitesLead")} from={t("settingsMobile:sections.account")}>
      <Panel loose>
        <View style={st.uses}>
          <Txt kind="row" style={st.grow}>{t("usesLabel")}</Txt>
          <RoundButton icon="minus_circle-regular" label={t("settingsMobile:me.less")} size={40} disabled={uses <= 1} onPress={() => setUses((n) => Math.max(1, n - 1))} />
          <Title size="section" center style={st.count}>{String(uses)}</Title>
          <RoundButton icon="plus-bold" label={t("settingsMobile:me.more")} size={40} disabled={uses >= MOST} onPress={() => setUses((n) => Math.min(MOST, n + 1))} />
        </View>
        <Txt kind="note" tone="ink3" style={st.label}>{t("expiryLabel")}</Txt>
        <Segmented label={t("expiryLabel")} value={days} onChange={setDays} options={DAYS.map((key) => ({ key, label: t("days", { count: Number(key) }) }))} />
        <Button kind="action" wide icon="key-regular" busy={pending} onPress={() => void run(undefined)} style={st.make}>{t("create")}</Button>
      </Panel>
      {page.status === "refused" ? (
        <Message title={t("loadError")} style={st.trouble}><Button icon="arrow_clockwise-bold" onPress={() => void page.reload()}>{t("retry")}</Button></Message>
      ) : (
        <>
          <Caption>{t("filter_active")}</Caption>
          {page.data ? (
            <Panel>{live.length > 0 ? live.map((row) => <InviteLine key={row.card.id} row={row} onShare={share} />) : <EmptyLine title={t(rows.length > 0 ? "emptyFilter_active" : "emptyTitle")} />}</Panel>
          ) : <Panel loose style={st.waiting}>{[0, 1].map((i) => <Bone key={i} height={34} rank={i} />)}</Panel>}
          {past.length > 0 ? (
            <>
              <Caption>{t("settingsMobile:me.invitesPast")}</Caption>
              <Panel>{past.map((row) => <InviteLine key={row.card.id} row={row} />)}</Panel>
            </>
          ) : null}
        </>
      )}
    </MePage>
  );
}

/** Une clé : combien de comptes elle a ouverts, jusqu'à quand, et par qui elle a servi. */
function InviteLine({ row, onShare }: { row: AdminInviteRow; onShare?: (url: string) => void }) {
  const { t } = useTranslation("adminInvites");
  const { card, expiry } = row;
  const used = card.maxUses === 1 ? t(card.currentUses > 0 ? "usesSingleUsed" : "usesSingleUnused") : t("usesCount", { current: card.currentUses, max: card.maxUses });
  const until = expiry ? t(expiry.key as "expiresIn", { when: expiry.when ?? "" }) : null;
  return (
    <Row
      title={card.key} note={[used, until, card.usedBy.join(", ") || null].filter(Boolean).join("\n")}
      right={onShare ? <RoundButton icon="share_network-regular" label={t("share")} size={40} onPress={() => onShare(card.url)} /> : <Tag>{t(`status_${card.status}`)}</Tag>}
    />
  );
}

const st = StyleSheet.create({
  uses: { flexDirection: "row", alignItems: "center", gap: 12 },
  grow: { flex: 1 },
  count: { minWidth: 34 },
  label: { marginTop: 18, marginBottom: 8 },
  make: { marginTop: 18 },
  trouble: { marginTop: 24 },
  waiting: { gap: 18 },
});

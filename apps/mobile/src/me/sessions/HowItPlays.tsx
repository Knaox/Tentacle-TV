import { useMemo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { humanizeReason } from "@tentacle-tv/shared";
import type { AdminPlaybackExplanation } from "@tentacle-tv/core/generated/AdminPlaybackExplanation";
import type { AdminSessionCard } from "@tentacle-tv/core/generated/AdminSessionCard";
import { Tag, Title, Txt } from "@/kit";
import { Sheet, SheetScroll } from "@/kit/shell";
import { useLast } from "../parts/useLast";
import { deliveryWords } from "./delivery";

/** Les raisons de Jellyfin, en mots d'administrateur. */
export function useReasons({ reasons }: AdminPlaybackExplanation): string[] {
  const { t } = useTranslation("sessions");
  return useMemo(() => reasons.map((line) => t(line.key as "reason.DirectPlayError", { ...Object.fromEntries(line.params), defaultValue: humanizeReason(line.reason) })), [reasons, t]);
}

/** Comment ce titre arrive à son appareil : ce que le serveur fait, pourquoi, ce qui change, d'où il part. */
export function HowItPlays({ card, onClose }: { card: AdminSessionCard | null; onClose: () => void }) {
  const { t } = useTranslation("sessions");
  const shown = useLast(card);
  return (
    <Sheet visible={card !== null} onClose={onClose} label={shown?.title.full ?? t("title")}>
      <SheetScroll>{shown ? <Body card={shown} /> : null}</SheetScroll>
    </Sheet>
  );
}

function Body({ card }: { card: AdminSessionCard }) {
  const { t } = useTranslation(["sessions", "settingsMobile"]);
  const reasons = useReasons(card.explanation);
  const { encoder, changes } = card.explanation;
  const words = deliveryWords(card.delivery);
  const direct = card.delivery === "direct";
  const work = [
    encoder === null ? null : encoder === "software" ? t("sessions:software") : t("sessions:encoderHardware", { name: encoder }),
    card.completion !== null ? t("sessions:completion", { percent: card.completion }) : null,
  ].filter(Boolean).join(", ");
  return (
    <>
      <Title size="card">{card.title.title}</Title>
      <Txt kind="note" tone="ink2" style={st.under}>{[card.title.episode, card.userName, card.appText].filter(Boolean).join("\n")}</Txt>
      <View style={st.kind}>
        <Tag tone={words.tone}>{t(`sessions:${words.label}`)}</Tag>
        <Txt tone="ink2">{t(`sessions:${words.hint}`)}</Txt>
        {work ? <Txt kind="note" tone="ink3">{work}</Txt> : null}
      </View>
      {direct ? null : <Part title={t("sessions:why")} text={reasons.join("\n") || t("sessions:whyUnknown")} />}
      {changes.length > 0 ? <Part title={t("sessions:changes")} text={changes.join("\n")} /> : null}
      {card.sourceLine ? <Part title={t("sessions:source")} text={card.sourceLine} /> : null}
      {card.fromExtension ? <Part title={t("settingsMobile:me.liveTracking")} text={t("sessions:extensionPlayback")} /> : null}
      {card.viaTentacle ? <Part title={t("sessions:viaTentacle")} text={t("sessions:viaTentacleHint")} /> : null}
    </>
  );
}

function Part({ title, text }: { title: string; text: string }) {
  return (
    <View style={st.part}>
      <Txt kind="caption" tone="ink3">{title}</Txt>
      <Txt>{text}</Txt>
    </View>
  );
}

const st = StyleSheet.create({
  under: { marginTop: 4 },
  kind: { marginTop: 18, gap: 8 },
  part: { marginTop: 18, gap: 3 },
});

import { useMemo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { AdminSessionCard } from "@tentacle-tv/core/generated/AdminSessionCard";
import type { Said } from "@tentacle-tv/core/generated/Said";
import { Tag, Title, Txt } from "@/kit";
import { Sheet, SheetScroll } from "@/kit/shell";
import { useSay } from "@/utils/said";
import { useLast } from "../parts/useLast";
import { deliveryWords } from "./delivery";

/** Comment ce titre arrive à son appareil : ce que le serveur fait, pourquoi, ce qui change, d'où il part. */
export function HowItPlays({ card, reasons, onClose }: { card: AdminSessionCard | null; reasons: readonly Said[]; onClose: () => void }) {
  const { t } = useTranslation("sessions");
  const shown = useLast(useMemo(() => (card ? { card, reasons } : null), [card, reasons]));
  return (
    <Sheet visible={card !== null} onClose={onClose} label={shown?.card.title.full ?? t("title")}>
      <SheetScroll>{shown ? <Body {...shown} /> : null}</SheetScroll>
    </Sheet>
  );
}

function Body({ card, reasons }: { card: AdminSessionCard; reasons: readonly Said[] }) {
  const { t } = useTranslation(["sessions", "settingsMobile"]);
  const { sayAll } = useSay();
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
      {direct ? null : <Part title={t("sessions:why")} text={sayAll(reasons, "\n") || t("sessions:whyUnknown")} />}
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

import { useEffect, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { Button, Chips, Field, Title, Txt } from "@/kit";
import { Sheet, SheetScroll } from "@/kit/shell";
import { MessageBanner } from "@/session/MessageBanner";
import { useLast } from "../parts/useLast";
import type { Draft, Recipient } from "./useLive";

const HEADER_MAX = 100;
const TEXT_MAX = 1_000;
const STAYS = [
  { key: "closed", ms: null, word: "durationUntilClosed" },
  { key: "10", ms: 10_000, word: "duration10" },
  { key: "30", ms: 30_000, word: "duration30" },
  { key: "60", ms: 60_000, word: "duration60" },
] as const;
type Stay = (typeof STAYS)[number]["key"];

interface MessageSheetProps {
  to: Recipient | null;
  onClose: () => void;
  /** Faux : il n'est pas parti, la feuille garde le texte et le dit. */
  onSend: (to: Recipient, draft: Draft) => Promise<boolean>;
}

/**
 * Un mot à quelqu'un qui regarde, ou à toute une salle. D'office il reste jusqu'à ce qu'on le ferme : un message
 * d'administrateur est fait pour être lu. L'aperçu montre le bandeau tel qu'il arrivera.
 */
export function MessageSheet({ to, onClose, onSend }: MessageSheetProps) {
  const { t } = useTranslation("sessions");
  const shown = useLast(to);
  const [header, setHeader] = useState("");
  const [text, setText] = useState("");
  const [stay, setStay] = useState<Stay>("closed");
  const [state, setState] = useState<"idle" | "sending" | "failed">("idle");
  // Un autre destinataire repart d'une feuille blanche ; le même retrouve son brouillon.
  useEffect(() => { setHeader(""); setText(""); setStay("closed"); setState("idle"); }, [shown?.id]);
  if (!shown) return null;
  const title = shown.kind === "session" ? t("composerTitle", { name: shown.name }) : t("composerGroupTitle");
  const chat = shown.kind === "group" && shown.toChat;
  const ms = STAYS.find((one) => one.key === stay)?.ms ?? null;
  const send = async () => {
    setState("sending");
    const gone = await onSend(shown, { header: header.trim(), text: text.trim(), timeoutMs: chat ? null : ms });
    setState(gone ? "idle" : "failed");
    if (!gone) return;
    setHeader("");
    setText("");
    onClose();
  };
  return (
    <Sheet visible={to !== null} onClose={onClose} label={title}>
      <SheetScroll>
        <Title size="card">{title}</Title>
        {chat ? <Txt kind="note" tone="ink2" style={st.lead}>{t("composerChatHint")}</Txt> : null}
        <View style={st.form}>
          <Field label={t("composerHeader")} value={header} onChange={setHeader} maxLength={HEADER_MAX} returnKeyType="next" />
          <Field label={t("composerText")} value={text} onChange={setText} maxLength={TEXT_MAX} multiline />
          {chat ? null : (
            <>
              <Chips wrap label={t("composerDuration")} value={stay} onChange={setStay} options={STAYS.map(({ key, word }) => ({ key, label: t(word) }))} />
              <View style={st.preview}>
                <Txt kind="caption" tone="ink3">{shown.kind === "session" ? t("composerPreviewFor", { name: shown.name }) : t("composerPreview")}</Txt>
                <MessageBanner header={header.trim()} text={text.trim() || t("composerPreviewEmpty")} durationMs={ms} still />
              </View>
            </>
          )}
          {state === "failed" ? <View accessibilityRole="alert"><Txt kind="note" tone="bad">{t("composerFailed")}</Txt></View> : null}
          <Button kind="action" wide icon="paper_plane_right-fill" busy={state === "sending"} disabled={!text.trim()} onPress={() => void send()}>{t("send")}</Button>
        </View>
      </SheetScroll>
    </Sheet>
  );
}

const st = StyleSheet.create({
  lead: { marginTop: 6 },
  form: { marginTop: 16, gap: 16 },
  preview: { gap: 8 },
});

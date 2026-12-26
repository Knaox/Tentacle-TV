import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { RapidQr } from "@tentacle-tv/core/generated/RapidQr";
import { GiantTitle, Txt } from "@/kit";
import { clock, spaced, spelled } from "./codeShape";
import { QrCode } from "./QrCode";
import { useSecondsLeft } from "./useSecondsLeft";

const QR_SIDE = 232;

interface ShownCodeProps {
  code: string;
  qr: RapidQr | null;
  /** Ce que fait l'autre appareil de ce code. */
  how: string;
  /** Ce qu'il reste à savoir : par où passe le code, quel serveur. */
  note?: string | null;
  /** À quelle heure il ne vaudra plus rien ; `null` : on ne le sait pas (Jellyfin). */
  until: number | null;
  width?: number;
}

/** Un code montré ici : son QR code, ses chiffres en grand, et le temps qui lui reste. */
export function ShownCode({ code, qr, how, note, until, width }: ShownCodeProps) {
  const { t } = useTranslation("quickConnect");
  return (
    <View style={st.shown}>
      {qr ? <QrCode qr={qr} size={QR_SIDE} label={t("title")} /> : null}
      <View accessible accessibilityLabel={`${t("codeLabel")} : ${spelled(code)}`}>
        <GiantTitle size="page" max={76} lines={1} width={width} tone="key">{spaced(code)}</GiantTitle>
      </View>
      <View style={st.words}>
        <Txt tone="ink2">{how}</Txt>
        {note ? <Txt kind="note" tone="ink3">{note}</Txt> : null}
        {until === null ? null : <Left until={until} />}
      </View>
    </View>
  );
}

function Left({ until }: { until: number }) {
  const { t } = useTranslation("quickConnect");
  const seconds = useSecondsLeft(until);
  return <Txt kind="note" tone="ink3" num>{t("expiresIn", { time: clock(seconds) })}</Txt>;
}

const st = StyleSheet.create({ shown: { gap: 18 }, words: { gap: 6 } });

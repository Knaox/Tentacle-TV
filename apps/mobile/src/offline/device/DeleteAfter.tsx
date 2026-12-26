import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { Caption, Chips } from "@/kit";
import type { Say } from "../parts/words";

/** Les délais offerts, en minutes ; `null` : on garde. */
const DELAYS = [null, 0, 60, 360, 720, 1_440] as const;
export type DeleteDelay = number | null;

export function delayText(delay: DeleteDelay, t: Say): string {
  if (delay === null) return t("offline:deleteNever");
  if (delay === 0) return t("offline:deleteAtOnce");
  return delay === 60 ? t("offline:deleteAfterHour") : t("offline:deleteAfterHours", { hours: Math.round(delay / 60) });
}

const keyOf = (delay: DeleteDelay): string => String(delay ?? "never");

/** « Supprimer après visionnage » : jamais, aussitôt, ou tant d'heures après. */
export function DeleteAfter({ value, onChange }: { value: DeleteDelay | undefined; onChange: (delay: DeleteDelay) => void }) {
  const { t } = useTranslation("offline");
  // Un délai posé ailleurs (le bureau en offre d'autres) garde sa place parmi les choix.
  const known = value === undefined || (DELAYS as readonly DeleteDelay[]).includes(value) ? DELAYS : [...DELAYS, value];
  return (
    <View style={st.block}>
      <Caption>{t("deleteAfterShort")}</Caption>
      <Chips
        label={t("deleteAfterShort")} value={value === undefined ? "" : keyOf(value)}
        options={known.map((delay) => ({ key: keyOf(delay), label: delayText(delay, t as Say) }))}
        onChange={(key) => onChange(key === "never" ? null : Number(key))}
      />
    </View>
  );
}

const st = StyleSheet.create({ block: { marginTop: 4, marginBottom: 10 } });

import type { StyleProp, TextStyle } from "react-native";
import { useTranslation } from "react-i18next";
import { useCoreQuery, useWhenTexts } from "@tentacle-tv/api-client";
import { Txt } from "@/kit";
import { phraseText, type Say } from "../parts/words";

/** Quand un titre vu quittera l'appareil : « Se supprime dans 3 h », et plus loin qu'un jour, sa date. `at` : en secondes. */
export function DeletionNote({ at, style }: { at: number; style?: StyleProp<TextStyle> }) {
  const { t, i18n } = useTranslation(["offline", "downloads"]);
  const soon = useCoreQuery({ domain: "offline", type: "deletionText", at, lang: i18n.language });
  const [date] = useWhenTexts([{ atMs: at * 1_000, style: "moment" }]);
  if (soon.data === undefined || (soon.data === null && !date)) return null;
  return <Txt kind="note" tone="warn" style={style}>{soon.data === null ? t("downloads:autoDeleteScheduledOn", { date }) : phraseText(soon.data, t as Say)}</Txt>;
}

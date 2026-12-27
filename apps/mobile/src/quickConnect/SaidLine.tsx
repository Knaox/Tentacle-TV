import { View } from "react-native";
import { useTranslation } from "react-i18next";
import { Txt } from "@/kit";
import type { Said } from "./joinSteps";
import { refusalText } from "./refusalWords";

type Translate = (key: string, values?: Record<string, string | number>) => string;

/** Ce qui n'a pas abouti, en mots. */
export function saidText(said: Said, t: Translate): string {
  if ("refusal" in said) return refusalText(said.refusal, t);
  if ("state" in said) return t(`quickConnect:states.${said.state}`);
  return t(said.notice === "request" ? "quickConnect:phone.requestHere" : "quickConnect:notQuickConnectQr");
}

export function SaidLine({ said }: { said: Said }) {
  const { t } = useTranslation("quickConnect");
  return <View accessible accessibilityRole="alert" accessibilityLiveRegion="polite"><Txt kind="note" tone="bad">{saidText(said, t)}</Txt></View>;
}

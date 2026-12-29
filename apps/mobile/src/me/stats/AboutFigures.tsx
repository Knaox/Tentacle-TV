import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { Said } from "@tentacle-tv/core/generated/Said";
import { Txt } from "@/kit";
import { useSay } from "@/utils/said";
import { Block } from "./parts";

/** D'où viennent ces chiffres : ce qui est mesuré, ce qui est estimé, et ce qui n'est pas su. */
export function AboutFigures({ lines }: { lines: readonly Said[] }) {
  const { t } = useTranslation("stats");
  const { say } = useSay();
  return <Block title={t("aboutTitle")}><View style={st.lines}>{lines.map(say).map((line) => <Txt key={line} kind="note" tone="ink3">{line}</Txt>)}</View></Block>;
}

const st = StyleSheet.create({ lines: { gap: 8, maxWidth: 620 } });

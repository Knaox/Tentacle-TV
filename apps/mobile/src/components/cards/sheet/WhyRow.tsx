import { memo, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { Txt } from "@/kit";

/** « Pourquoi ce titre » : la phrase de la recommandation, en tête de sa feuille. */
export const WhyRow = memo(function WhyRow({ children }: { children: ReactNode }) {
  const { t } = useTranslation("titleMobile");
  return (
    <View style={st.why}>
      <Txt kind="caption" tone="ink3">{t("why")}</Txt>
      {typeof children === "string" ? <Txt tone="ink2">{children}</Txt> : children}
    </View>
  );
});

const st = StyleSheet.create({ why: { gap: 4, marginBottom: 16 } });

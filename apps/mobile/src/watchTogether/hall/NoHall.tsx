import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { Button, Gutter, Message, Spinner } from "@/kit";
import { ScreenScroll } from "@/kit/navigation";

/** Pas de soirée ici : elle s'ouvre encore, ou ce compte n'y a pas droit (un lien, une notification d'hier). */
export function NoHall({ waiting, onBack }: { waiting: boolean; onBack: () => void }) {
  const { t } = useTranslation("watchTogether");
  if (waiting) return <ScreenScroll belowHeader><View style={st.waiting}><Spinner size={26} tone="ink3" /></View></ScreenScroll>;
  return (
    <ScreenScroll belowHeader>
      <Gutter style={st.message}><Message art="mascot" title={t("hallTitle")} text={t("noGroup")}><Button kind="action" onPress={onBack}>{t("back")}</Button></Message></Gutter>
    </ScreenScroll>
  );
}

const st = StyleSheet.create({ waiting: { paddingTop: 160, alignItems: "center" }, message: { paddingTop: 40 } });

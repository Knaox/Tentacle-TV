import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { Gutter, Title, useKitSize } from "@/kit";
import { Sheet } from "@/kit/shell";
import { ChatPanel } from "./ChatPanel";

interface ChatSheetProps {
  visible: boolean;
  /** Ouverte pour répondre : le champ prend le clavier dès que la feuille est posée. */
  compose?: boolean;
  onClose: () => void;
}

/** La conversation, au-dessus de la page. Elle garde sa hauteur quel que soit le nombre de messages, et se replie au-dessus du clavier. */
export const ChatSheet = memo(function ChatSheet({ visible, compose, onClose }: ChatSheetProps) {
  const { t } = useTranslation("watchTogether");
  const { height } = useKitSize();
  return (
    <Sheet visible={visible} onClose={onClose} label={t("chatTitle")}>
      <Gutter style={[st.sheet, { height: Math.round(height * 0.72) }]}>
        <View style={st.title}><Title size="section">{t("chatTitle")}</Title></View>
        <ChatPanel sheet compose={compose} />
      </Gutter>
    </Sheet>
  );
});

const st = StyleSheet.create({ sheet: { flexShrink: 1, paddingTop: 12, paddingBottom: 14 }, title: { marginBottom: 12 } });

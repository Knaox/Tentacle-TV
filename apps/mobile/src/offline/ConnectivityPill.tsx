import { memo, useState } from "react";
import { StyleSheet } from "react-native";
import { useTranslation } from "react-i18next";
import { Press, SkinProvider, Tag, reach } from "@/kit";
import { ConnectivitySheet } from "./ConnectivitySheet";
import { useConnectivity } from "./useConnectivity";

/**
 * « Hors ligne », dans l'en-tête ou la colonne : rien en ligne ; un appui dit pourquoi, et comment en sortir.
 * `thin` : la colonne repliée n'a que la place du signe ; le mot reste dit à voix haute.
 */
export const ConnectivityPill = memo(function ConnectivityPill({ thin = false }: { thin?: boolean }) {
  const { t } = useTranslation("offline");
  const { state } = useConnectivity();
  const [open, setOpen] = useState(false);
  if (state !== "offline-auto" && state !== "offline-manual") return null;
  return (
    <SkinProvider>
      <Press label={t("a11yPill")} onPress={() => setOpen(true)} hitSlop={reach(HEIGHT)}>
        <Tag tone="warn" icon="wifi_slash-regular" style={st.pill}>{thin ? "" : t("pill")}</Tag>
      </Press>
      <ConnectivitySheet visible={open} onClose={() => setOpen(false)} />
    </SkinProvider>
  );
});

const HEIGHT = 30;
const st = StyleSheet.create({ pill: { height: HEIGHT, paddingHorizontal: 11, borderRadius: HEIGHT / 2 } });

import { memo, useState } from "react";
import { StyleSheet } from "react-native";
import { useTranslation } from "react-i18next";
import { Press, SkinProvider, Tag, reach } from "@/kit";
import { DataSaverSheet } from "./DataSaverSheet";
import { useConnectivity } from "./useConnectivity";
import { useDataSaverActive } from "./useDataSaver";

/**
 * « Économie », seulement quand elle est active ET en ligne. Elle change des choses visibles (images plus douces) : sans
 * explication, ça se lit comme un défaut. `thin` : le signe seul, dans la colonne repliée.
 */
export const DataSaverPill = memo(function DataSaverPill({ thin = false }: { thin?: boolean }) {
  const { t } = useTranslation("downloads");
  const { state } = useConnectivity();
  const active = useDataSaverActive();
  const [open, setOpen] = useState(false);
  if (!active || state === "offline-auto" || state === "offline-manual") return null;
  return (
    <SkinProvider>
      <Press label={t("saverPopoverTitle")} onPress={() => setOpen(true)} hitSlop={reach(HEIGHT)}>
        <Tag icon="gauge-regular" style={st.pill}>{thin ? "" : t("saverChip")}</Tag>
      </Press>
      <DataSaverSheet visible={open} onClose={() => setOpen(false)} />
    </SkinProvider>
  );
});

const HEIGHT = 30;
const st = StyleSheet.create({ pill: { height: HEIGHT, paddingHorizontal: 11, borderRadius: HEIGHT / 2 } });

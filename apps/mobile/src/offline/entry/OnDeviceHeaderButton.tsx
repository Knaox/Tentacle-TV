import { StyleSheet, View } from "react-native";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { useOfflineVisibility } from "@/hooks/offline/useOfflineVisibility";
import { Icon, Press, reach } from "@/kit";
import { PulseDot } from "./PulseDot";

const SIZE = 22;

/** « Sur cet appareil », dans l'en-tête de l'accueil hors ligne ; un point y bat tant qu'un titre arrive. */
export function OnDeviceHeaderButton() {
  const { t } = useTranslation("offline");
  const router = useRouter();
  const { visible, active } = useOfflineVisibility();
  if (!visible) return null;
  const label = active > 0 ? `${t("a11yOnDeviceButton")}, ${t("a11yTransferActive")}` : t("a11yOnDeviceButton");
  return (
    <Press label={label} onPress={() => router.push("/on-device")} hitSlop={reach(SIZE)}>
      <View style={st.wrap}>
        <Icon name="device_mobile-regular" size={SIZE} tone="ink" />
        {active > 0 ? <PulseDot size={8} /> : null}
      </View>
    </Press>
  );
}

const st = StyleSheet.create({ wrap: { width: SIZE, height: SIZE, alignItems: "center", justifyContent: "center" } });

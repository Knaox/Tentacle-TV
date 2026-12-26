import { useLocalSearchParams } from "expo-router";
import { DeviceScreen } from "@/offline/device/DeviceScreen";

export default function OnDeviceRoute() {
  // `?item=` : le titre que le suivi en direct (Live Activity, notification) vient montrer.
  const { item } = useLocalSearchParams<{ item?: string }>();
  return <DeviceScreen focusItemId={typeof item === "string" ? item : null} />;
}

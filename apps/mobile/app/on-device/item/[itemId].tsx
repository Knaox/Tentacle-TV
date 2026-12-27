import { Redirect, useLocalSearchParams } from "expo-router";

/** L'adresse des notifications d'hier : un titre gardé a la même fiche en ligne et hors ligne. */
export default function OfflineItemRoute() {
  const { itemId } = useLocalSearchParams<{ itemId: string }>();
  return <Redirect href={itemId ? `/media/${encodeURIComponent(itemId)}` : "/on-device"} />;
}

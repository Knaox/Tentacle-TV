import { Redirect, useLocalSearchParams } from "expo-router";

const JELLYFIN_ID = /^[0-9a-f]{32}$/i;

/** Une série gardée a la même fiche en ligne et hors ligne. Sans identifiant (rangée par son nom) : la liste. */
export default function OnDeviceSeriesRoute() {
  const { seriesKey } = useLocalSearchParams<{ seriesKey: string }>();
  return <Redirect href={seriesKey && JELLYFIN_ID.test(seriesKey) ? `/media/${seriesKey}` : "/on-device"} />;
}

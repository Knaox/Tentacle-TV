import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { useCoreQuery } from "@tentacle-tv/api-client";
import { Button } from "@/kit";

export const ENTRY_ROUTE = "/(auth)/quick-connect";

/** « Utiliser la connexion rapide », à la connexion d'un serveur : seulement s'il sait la faire. Sinon, pas un mot. */
export function QuickConnectDoor({ serverUrl }: { serverUrl: string }) {
  const { t } = useTranslation("quickConnect");
  const router = useRouter();
  const ways = useCoreQuery({ domain: "rapid", type: "ways", serverUrl });
  if (!ways.data?.showCode && !ways.data?.join) return null;
  return <Button wide icon="device_mobile-regular" onPress={() => router.push(ENTRY_ROUTE)}>{t("use")}</Button>;
}

/** Avant toute adresse : le QR code d'un appareil connecté la donne, il n'y a rien à taper. */
export function QuickConnectFirst() {
  const { t } = useTranslation("quickConnect");
  const router = useRouter();
  return <Button wide icon="device_mobile-regular" onPress={() => router.push(ENTRY_ROUTE)}>{t("use")}</Button>;
}

/** Le Quick Connect d'un Jellyfin joint en direct, s'il est ouvert. */
export function JellyfinQuickConnectDoor({ baseUrl }: { baseUrl: string }) {
  const { t } = useTranslation("auth");
  const router = useRouter();
  const open = useCoreQuery({ domain: "connect", type: "quickConnectEnabled", baseUrl });
  if (!open.data) return null;
  return <Button wide icon="device_mobile-regular" onPress={() => router.push(ENTRY_ROUTE)}>{t("auth:quickConnectUse")}</Button>;
}

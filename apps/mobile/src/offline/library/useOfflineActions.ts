import { useCallback } from "react";
import { Alert } from "react-native";
import { useTranslation } from "react-i18next";
import { useUserId } from "@tentacle-tv/api-client";
import { removeOfflineEntry, setLocalWatched, syncPlayback, type OfflineEntry } from "@/offline/engineApi";
import { useOfflineMode } from "@/offline/useOfflineMode";

/**
 * La coche « vu » des fiches locales, pour un titre ou une série entière —
 * même contrat que le bureau.
 *
 * La base du moteur d'abord : c'est elle que lisent le catalogue et la fiche.
 * Le geste rejoint sa file, « non vu » compris ; en ligne, elle part dans la
 * foulée. Hors ligne, même à la main alors que le serveur répond, elle attend.
 */
export function useLocalWatchedToggle(): (itemIds: readonly string[], played: boolean) => void {
  const userId = useUserId();
  const offline = useOfflineMode();

  return useCallback((itemIds, played) => {
    if (userId === null) return;
    void setLocalWatched([...itemIds], played)
      .then(() => (offline ? undefined : syncPlayback("pending")))
      .catch(() => undefined);
  }, [userId, offline]);
}

/**
 * Retirer des titres de l'appareil, après confirmation — le fichier ne part
 * que pour ce compte (un autre compte qui l'a gardé le conserve). La fiche qui
 * l'a demandé n'a rien à faire de plus : elle se referme d'elle-même quand son
 * titre quitte la base, comme s'il était retiré depuis l'écran de gestion —
 * une navigation ici en ferait deux.
 */
export function useRemoveFromDevice(): (entries: readonly OfflineEntry[], title: string) => void {
  const { t } = useTranslation(["offline", "common"]);
  const userId = useUserId();

  return useCallback((entries, title) => {
    if (userId === null || entries.length === 0) return;
    const single = entries.length === 1;
    Alert.alert(
      single ? t("offline:removeConfirmTitle") : t("offline:bulkRemoveConfirmTitle", { count: entries.length }),
      single ? t("offline:removeConfirmMessage") : `${title}\n\n${t("offline:bulkRemoveConfirmMessage")}`,
      [
        { text: t("common:cancel"), style: "cancel" },
        {
          text: t("offline:remove"),
          style: "destructive",
          onPress: () => {
            void (async () => {
              for (const entry of entries) await removeOfflineEntry(userId, entry.id).catch(() => undefined);
            })();
          },
        },
      ],
    );
  }, [userId, t]);
}

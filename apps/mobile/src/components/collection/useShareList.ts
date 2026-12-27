/** PARTAGER une liste : le serveur en fait un lien, le système sa feuille. `null` : ce compte, ou ce serveur, ne partage pas. */
import { useCallback, useState, type RefObject } from "react";
import type { View } from "react-native";
import { useTranslation } from "react-i18next";
import { askOrRefuse, useCoreFeature, useCoreQuery, useCoreSession } from "@tentacle-tv/api-client";
import type { UserList } from "@tentacle-tv/core/generated/UserList";
import { toast } from "@/kit/shell";
import { shareLink } from "@/utils/shareLink";

export function useShareList(list: UserList, from: RefObject<View | null>): { share: () => void; busy: boolean } | null {
  const { t } = useTranslation("common");
  const here = useCoreFeature("community.share");
  const allowed = useCoreQuery(here ? { domain: "community", type: "shareAccess" } : null);
  const server = useCoreSession()?.serverUrl;
  const [busy, setBusy] = useState(false);
  const share = useCallback(() => {
    if (busy || !server) return;
    setBusy(true);
    askOrRefuse({ domain: "community", type: "shareCreate", likes: list === "favorites" })
      .then((made) => {
        const { token } = made as { token?: string };
        if (!token) throw new Error("pas de lien");
        return shareLink(`${server.replace(/\/$/, "")}/share/${token}`, from.current);
      })
      .catch(() => toast({ text: t("shareFailed"), icon: "warning_circle-regular" }))
      .finally(() => setBusy(false));
  }, [busy, server, list, from, t]);
  return here && allowed.data === true && server ? { share, busy } : null;
}

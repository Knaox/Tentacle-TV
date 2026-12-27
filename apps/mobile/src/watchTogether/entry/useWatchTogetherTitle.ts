import { useCallback, useState } from "react";
import { useTranslation } from "react-i18next";
import { useOfflineMode } from "@/offline/useOfflineMode";
import { enterRoom } from "../session/enterRoom";
import { setRoomSheet } from "../session/roomSheets";
import { useRoomSession } from "../session/roomStore";

/**
 * « Regarder ensemble » depuis un titre, comme au bureau : hors groupe, le geste ouvre la salle avec CE titre au programme ; dans
 * un groupe, qui peut inviter invite ; un groupe en cours sur un AUTRE appareil du compte se rejoint ici, jamais un second. Un
 * membre qui ne peut pas inviter, un compte « rejoindre seulement », un téléphone hors ligne : `null`, aucun bouton.
 */
export function useWatchTogetherTitle(title: { id: string; kind: string } | null): { label: string; busy: boolean; run: () => void } | null {
  const { t } = useTranslation("watchTogether");
  const session = useRoomSession();
  const offline = useOfflineMode();
  const [busy, setBusy] = useState(false);
  const id = title?.id;
  const inGroup = session?.isInGroup === true;
  const elsewhere = session?.elsewhere != null;
  const name = session?.selfName ?? "";
  const run = useCallback(() => {
    if (!id) return;
    if (inGroup) return setRoomSheet("invite");
    setBusy(true);
    void (elsewhere
      ? enterRoom({ type: "sessionJoinHere" }, "elsewhereJoinFailed")
      : enterRoom({ type: "sessionCreate", itemId: id, groupName: t("direct.defaultGroupName", { name }) })
    ).finally(() => setBusy(false));
  }, [id, inGroup, elsewhere, name, t]);
  if (!title || !session || offline || title.kind === "BoxSet" || !session.mayCreate || (inGroup && !session.mayInvite)) return null;
  return { label: t(inGroup ? "inviteMembers" : elsewhere ? "elsewhereJoinHere" : "watchTogetherAction"), busy, run };
}

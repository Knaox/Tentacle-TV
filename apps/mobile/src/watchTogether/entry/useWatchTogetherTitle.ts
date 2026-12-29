import { useCallback, useState } from "react";
import { useTranslation } from "react-i18next";
import type { WtTitleAction } from "@tentacle-tv/core/generated/WtTitleAction";
import { useOfflineMode } from "@/offline/useOfflineMode";
import { enterRoom } from "../session/enterRoom";
import { setRoomSheet } from "../session/roomSheets";
import { useRoomSession } from "../session/roomStore";

const LABEL = { invite: "inviteMembers", joinHere: "elsewhereJoinHere", create: "watchTogetherAction" } as const satisfies Record<WtTitleAction, string>;

/**
 * « Regarder ensemble » depuis un titre, comme au bureau : hors groupe, le geste ouvre la salle avec CE titre au programme ; dans
 * un groupe, qui peut inviter invite ; un groupe en cours sur un AUTRE appareil du compte se rejoint ici, jamais un second. Un
 * membre qui ne peut pas inviter, un compte « rejoindre seulement », un téléphone hors ligne : `null`, aucun bouton.
 */
export function useWatchTogetherTitle(title: { id: string; together: boolean } | null): { label: string; busy: boolean; run: () => void } | null {
  const { t } = useTranslation("watchTogether");
  const session = useRoomSession();
  const offline = useOfflineMode();
  const [busy, setBusy] = useState(false);
  const id = title?.id;
  const action = session?.titleAction ?? null;
  const name = session?.selfName ?? "";
  const run = useCallback(() => {
    if (!id) return;
    if (action === "invite") return setRoomSheet("invite");
    setBusy(true);
    void (action === "joinHere"
      ? enterRoom({ type: "sessionJoinHere" }, "elsewhereJoinFailed")
      : enterRoom({ type: "sessionCreate", itemId: id, groupName: t("direct.defaultGroupName", { name }) })
    ).finally(() => setBusy(false));
  }, [id, action, name, t]);
  if (!title?.together || !action || offline) return null;
  return { label: t(LABEL[action]), busy, run };
}

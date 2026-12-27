import { useCallback, useState } from "react";
import { useTranslation } from "react-i18next";
import { useWatchTogetherOrIdle } from "@tentacle-tv/api-client";
import { toast } from "@/kit/shell";
import { useOfflineMode } from "@/offline/useOfflineMode";
import { openWtSheet } from "../wtSheets";

/**
 * « Regarder ensemble » depuis un titre — la règle du web (`DetailActionCapsule`) : hors groupe, le geste crée le
 * groupe avec CE titre au programme et ouvre sa feuille ; l'hôte d'un groupe y invite ; un groupe en cours sur un
 * AUTRE appareil du compte se rejoint ici (jamais un second groupe). Un membre qui n'est pas l'hôte, un compte
 * « rejoindre seulement » ou sans cette fonction, un téléphone hors ligne : `null`, aucun bouton.
 */
export function useWatchTogetherTitle(title: { id: string; kind: string } | null): { label: string; busy: boolean; run: () => void } | null {
  const { t } = useTranslation("watchTogether");
  const { isInGroup, isHost, mayCreate, elsewhere, actions } = useWatchTogetherOrIdle();
  const offline = useOfflineMode();
  const [busy, setBusy] = useState(false);
  const id = title?.id;
  const run = useCallback(() => {
    if (!id) return;
    if (isInGroup) { openWtSheet("invite"); return; }
    setBusy(true);
    const went = elsewhere ? actions.joinHere() : actions.create(id).then(() => { openWtSheet("room"); });
    went.catch(() => toast({ text: t(elsewhere ? "elsewhereJoinFailed" : "alreadyInGroup") })).finally(() => setBusy(false));
  }, [id, isInGroup, elsewhere, actions, t]);
  if (!title || offline || title.kind === "BoxSet" || !mayCreate || (isInGroup && !isHost)) return null;
  return { label: isInGroup ? t("inviteMembers") : elsewhere ? t("elsewhereJoinHere") : t("watchTogetherAction"), busy, run };
}

import { useCallback } from "react";
import { useTentacleConfig } from "@tentacle-tv/api-client";
import type { PickedProfileDto } from "@tentacle-tv/shared";
import { useServerUrl } from "@/providers/ServerUrlContext";
import { backToAccount, openProfile } from "@/session/engineSession";
import { commitMobilePick, type LaunchChoice, type ProfileGestures, type SwitchResult } from "./switchSession";

/** Ce que le moteur fait de la session d'un profil. */
export const PROFILE_GESTURES: ProfileGestures = { open: openProfile, back: backToAccount };

/** Valider le profil que le serveur vient d'ouvrir : la session bascule, et l'appareil retient ce choix (et celui du démarrage, `launch`). */
export function useCommitPick(): (picked: PickedProfileDto, launch?: LaunchChoice) => Promise<SwitchResult> {
  const { storage } = useTentacleConfig();
  const { serverUrl } = useServerUrl();
  return useCallback(
    (picked, launch) => commitMobilePick(picked, { storage, serverUrl: serverUrl ?? "", session: PROFILE_GESTURES }, launch),
    [storage, serverUrl],
  );
}

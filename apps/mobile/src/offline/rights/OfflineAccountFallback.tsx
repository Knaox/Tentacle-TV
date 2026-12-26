import { useEffect } from "react";
import { useRouter } from "expo-router";
import { useTentacleConfig } from "@tentacle-tv/api-client";
import { returnToAccountOffline } from "@/family/profiles/switchSession";
import { PROFILE_GESTURES } from "@/family/profiles/useCommitPick";
import { modeHomePath } from "@/octave/mode/octaveModeStore";
import { setManualOffline } from "../connectivityStore";
import { useConnectivity } from "../useConnectivity";
import { clearAccountFallbackNotice, noteAccountFallback } from "./accountFallbackNotice";
import { useActiveProfile } from "@/family/profiles/profileSessionState";

/**
 * Le hors ligne appartient au compte de l'appareil : plus de connexion pendant
 * la session d'un PROFIL (membre ou invité) → l'app revient d'elle-même au
 * compte (aucun code PIN ne se vérifie sans serveur), l'accueil devient son
 * catalogue local, et le message de passage hors ligne le dit
 * (`accountFallbackNotice`). Le hors ligne MANUEL n'existe pas pour un profil.
 * Au retour du réseau, rien n'est rouvert d'office. L'accueil rendu est celui du
 * MODE en cours (Octave reste Octave : `modeHomePath`). Un compte qui ne peut pas
 * revenir sans le serveur laisse la séance où elle est. Ne rend rien ; monté une
 * fois dans `OfflineShell`.
 */
export function OfflineAccountFallback() {
  const { storage } = useTentacleConfig();
  const router = useRouter();
  const { state } = useConnectivity();
  const profileSession = useActiveProfile() !== null;

  useEffect(() => {
    if (!profileSession) return;
    if (state === "offline-manual") setManualOffline(false);
    if (state !== "offline-auto") return;
    void returnToAccountOffline({ storage, session: PROFILE_GESTURES }).then((name) => {
      if (name === null) return;
      noteAccountFallback(name);
      if (router.canDismiss()) router.dismissAll();
      router.replace(modeHomePath() as never);
    });
  }, [profileSession, state, storage, router]);

  // Le réseau revenu : la ligne n'a plus rien à dire.
  useEffect(() => {
    if (state === "online") clearAccountFallbackNotice();
  }, [state]);

  return null;
}

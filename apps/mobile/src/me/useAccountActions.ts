/**
 * Les gestes qui quittent quelque chose : se déconnecter, changer de serveur, tout réinitialiser, supprimer son compte. Le
 * moteur les fait ; ici, ce qu'on dit avant et ce qu'on ferme autour. « Tout réinitialiser » ne touche jamais aux titres gardés.
 */
import { useCallback } from "react";
import { useOfflineList } from "@/hooks/offline/useOfflineList";
import { forgetAvatar } from "@/offline/avatarCache";
import { removeOfflineEntry } from "@/offline/engineApi";
import { stopOfflineRuntime } from "@/offline/engineRuntime";
import { askSession, forgetEverything, leaveServer, signOut } from "@/session/engineSession";
import { useAppSession } from "@/session/useAppSession";

export function useAccountActions() {
  const { userId } = useAppSession();
  const { data: kept } = useOfflineList(userId);

  /** `remove` : retirer d'abord les titres gardés de ce serveur, qu'aucun autre ne montrerait. */
  const changeServer = useCallback(async (remove: boolean) => {
    if (remove && userId) {
      for (const entry of kept ?? []) await removeOfflineEntry(userId, entry.id).catch(() => undefined);
    }
    if (userId) forgetAvatar(userId);
    stopOfflineRuntime();
    await leaveServer();
  }, [userId, kept]);

  const reset = useCallback(async () => {
    stopOfflineRuntime();
    await forgetEverything();
    return { ok: true };
  }, []);

  /** Le code du refus, ou `null` : c'est fait, et l'app est revenue à l'entrée. */
  const deleteAccount = useCallback(async (): Promise<string | null> => {
    const answer = await askSession({ domain: "accounts", type: "deleteAccount" });
    if (!answer.ok) return answer.code;
    stopOfflineRuntime();
    await forgetEverything();
    return null;
  }, []);

  return { keptTitles: kept?.length ?? 0, signOut, changeServer, reset, deleteAccount };
}

/**
 * L'INVITATION à choisir un personnage : la galerie s'ouvre d'elle-même une fois, devant un accueil qu'on a eu le temps de
 * voir. Le moteur dit si elle est due (`avatarInvitation`) et combien de temps attendre encore ; ici, on regarde l'heure.
 */
import { useCallback, useEffect, useState } from "react";
import { SkinProvider } from "@/kit";
import { whenNoModal } from "@/components/ui/modalGate";
import { askFamily } from "@/family/askFamily";
import { useAppSession } from "@/session/useAppSession";
import { useHomeSeen } from "@/startup/useHomeSeen";
import { useReportStartupOverlay } from "@/startup/useStartupOverlay";
import { useStartupTurn } from "@/startup/startupTurn";
import { AvatarGallerySheet } from "../gallery/AvatarGallerySheet";

export function AvatarInviteHost() {
  const { userId } = useAppSession();
  const turn = useStartupTurn("avatars");
  const { onHome, seenMs } = useHomeSeen();
  const [settledFor, setSettledFor] = useState<string | null>(null);
  const [open, setOpen] = useState(false);
  const undecided = userId !== null && settledFor !== userId;
  const looking = undecided && onHome;
  // Loin de l'accueil, elle ne retient personne : le code et les invitations d'amis passent.
  useReportStartupOverlay("avatars", open ? "active" : looking ? "pending" : "quiet");

  useEffect(() => {
    if (!looking || !turn) return undefined;
    let gone = false;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const ask = async () => {
      const answer = await askFamily({ domain: "family", type: "avatarInvitation", homeSeenMs: seenMs() });
      if (gone) return;
      if (answer.ok && answer.data.againMs !== null) {
        timer = setTimeout(() => void ask(), answer.data.againMs);
        return;
      }
      if (!answer.ok || !answer.data.show) return setSettledFor(userId);
      whenNoModal(() => {
        if (gone) return;
        setSettledFor(userId);
        setOpen(true);
        void askFamily({ domain: "family", type: "avatarInvitationShown" });
      });
    };
    void ask();
    return () => {
      gone = true;
      clearTimeout(timer);
    };
  }, [looking, turn, userId, seenMs]);

  const close = useCallback(() => setOpen(false), []);
  return <SkinProvider><AvatarGallerySheet visible={open} invite onClose={close} /></SkinProvider>;
}

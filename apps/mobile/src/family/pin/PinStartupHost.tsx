/** « Posez votre code PIN » au démarrage : la dernière des fenêtres, une fois par lancement au plus. Le moteur dit si elle est due. */
import { useCallback, useEffect, useState } from "react";
import { SkinProvider } from "@/kit";
import { whenNoModal } from "@/components/ui/modalGate";
import { useAppSession } from "@/session/useAppSession";
import { useStartupTurn } from "@/startup/startupTurn";
import { SETTLE_MS, useCalm } from "@/startup/useCalm";
import { useReportStartupOverlay } from "@/startup/useStartupOverlay";
import { askFamily } from "../askFamily";
import { PinInviteSheet } from "./PinInviteSheet";

export function PinStartupHost() {
  const { userId } = useAppSession();
  const turn = useStartupTurn("familyPin");
  const calm = useCalm();
  const [askedFor, setAskedFor] = useState<string | null>(null);
  const [open, setOpen] = useState(false);
  useReportStartupOverlay("familyPin", open ? "active" : "quiet");

  useEffect(() => {
    if (!userId || askedFor === userId || !turn || !calm) return undefined;
    let gone = false;
    const timer = setTimeout(async () => {
      const answer = await askFamily({ domain: "family", type: "pinWindow" });
      if (gone) return;
      if (!answer.ok || !answer.data) return setAskedFor(userId);
      whenNoModal(() => {
        if (gone) return;
        setAskedFor(userId);
        setOpen(true);
      });
    }, SETTLE_MS);
    return () => {
      gone = true;
      clearTimeout(timer);
    };
  }, [userId, askedFor, turn, calm]);

  const close = useCallback(() => setOpen(false), []);
  /** « Configurer plus tard » : le rappel se tait pour le COMPTE. Fermer sans répondre ne le tait que ce lancement-ci. */
  const later = useCallback(() => {
    void askFamily({ domain: "family", type: "firstRunStepDone", step: "pinSetup", skipped: true });
    setOpen(false);
  }, []);
  return <SkinProvider><PinInviteSheet visible={open} onLater={later} onClose={close} /></SkinProvider>;
}

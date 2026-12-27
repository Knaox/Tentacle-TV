/**
 * L'affiche d'une invitation reçue, montée une fois à la racine : au lancement, en direct quand le serveur le dit, ou
 * demandée par la cloche et les notifications (`requestFamilyPoster`). Le moteur choisit laquelle (`familyPoster`) ; un
 * lien ne fait que la désigner. Jamais sur le lecteur. Acceptée, elle laisse la place à « Bienvenue dans la famille ».
 */
import { useCallback, useEffect, useState } from "react";
import { usePathname, useRouter } from "expo-router";
import { useCoreQuery, useFamilyLive, useTentacleConfig } from "@tentacle-tv/api-client";
import type { FamilyInvitationReceived } from "@tentacle-tv/core/generated/FamilyInvitationReceived";
import { SkinProvider } from "@/kit";
import { whenNoModal } from "@/components/ui/modalGate";
import { useAppSession } from "@/session/useAppSession";
import { useCalm } from "@/startup/useCalm";
import { useReportStartupOverlay } from "@/startup/useStartupOverlay";
import { askFamily } from "../askFamily";
import { clearFamilyPosterRequest, useFamilyPosterRequest } from "../familyPosterStore";
import { PinInviteSheet } from "../pin/PinInviteSheet";
import { useFamilyAvailability } from "../useFamilyAvailability";
import { InvitationSheet } from "./InvitationSheet";

const FAMILY_PAGE = "/family";

export function FamilyInvitationHost() {
  const { mode } = useAppSession();
  const { available } = useFamilyAvailability();
  const { storage } = useTentacleConfig();
  // La Famille a changé ailleurs : le moteur relit ce qui se montre.
  const changed = useCallback(() => void askFamily({ domain: "family", type: "familyChanged" }), []);
  useFamilyLive({ token: storage.getItem("tentacle_token"), enabled: available, onChange: changed });

  const requestedId = useFamilyPosterRequest();
  const [dismissed, setDismissed] = useState<string[]>([]);
  const poster = useCoreQuery(mode === "server" ? { domain: "family", type: "familyPoster", dismissed, requestedId } as const : null);
  const found = poster.data ?? null;
  const [shown, setShown] = useState<FamilyInvitationReceived | null>(null);
  const [joined, setJoined] = useState<string | null>(null);
  const calm = useCalm();
  const pathname = usePathname();
  const router = useRouter();
  useReportStartupOverlay("family", found || joined ? "active" : poster.status === "loading" && mode === "server" ? "pending" : "quiet");

  // Demandée, mais déjà répondue, annulée ou échue : sa page dit où l'on en est.
  const lost = requestedId !== null && poster.status === "ready" && found?.id !== requestedId;
  useEffect(() => {
    if (!lost) return;
    clearFamilyPosterRequest();
    if (pathname !== FAMILY_PAGE) router.push(FAMILY_PAGE as never);
  }, [lost, pathname, router]);

  useEffect(() => {
    if (!found || !calm) return undefined;
    let gone = false;
    whenNoModal(() => { if (!gone) setShown(found); });
    return () => { gone = true; };
  }, [found, calm]);

  const dismiss = useCallback((id: string) => {
    setDismissed((was) => [...was, id]);
    clearFamilyPosterRequest();
  }, []);
  const later = useCallback((id: string) => {
    dismiss(id);
    // Elle se tait un jour ; la cloche garde l'invitation. L'appel peut échouer : pour ce lancement, elle est écartée.
    void askFamily({ domain: "family", type: "familyReply", id, reply: "later" });
  }, [dismiss]);
  const answered = useCallback(async (invitation: FamilyInvitationReceived, accepted: boolean) => {
    dismiss(invitation.id);
    if (!accepted) return;
    const page = await askFamily({ domain: "family", type: "familyPage" });
    if (!page.ok || !page.data?.ownPin?.advised) return;
    // Proposé ici : le premier lancement et le rappel ne le redemandent pas derrière.
    void askFamily({ domain: "family", type: "firstRunStepDone", step: "pinSetup", skipped: false });
    setJoined(invitation.ownerName);
  }, [dismiss]);
  const closeJoined = useCallback(() => setJoined(null), []);

  return (
    <SkinProvider>
      <InvitationSheet invitation={shown} visible={found !== null && shown?.id === found.id && calm} onLater={later} onAnswered={answered} />
      <PinInviteSheet visible={joined !== null} owner={joined} onLater={closeJoined} onClose={closeJoined} />
    </SkinProvider>
  );
}

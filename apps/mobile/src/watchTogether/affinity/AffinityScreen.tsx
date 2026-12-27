import { useEffect, useRef } from "react";
import { useTranslation } from "react-i18next";
import { useIsFocused } from "@react-navigation/native";
import { Button, Gutter, Message, SkinProvider, useLook } from "@/kit";
import { ScreenScroll, useScreenBack } from "@/kit/navigation";
import { PageHead, usePageHeadRoom } from "@/kit/shell";
import type { RefineCardData } from "@/components/refine/useRefineDeck";
import { askAffinity } from "../session/roomDoor";
import { readRoom, useAffinityView } from "../session/roomStore";
import { AffinityDeck } from "./AffinityDeck";
import { AffinityKinds } from "./AffinityKinds";
import { MatchPage } from "./MatchPage";

/**
 * L'AFFINITÉ : tout le groupe juge la même pile. L'écran montre ce que le moteur dit de montrer — le choix du type, la pile, ou
 * le match, chez tous à la fois. Le quitter, c'est quitter l'affinité ; refermée par le groupe, elle rend la page d'avant.
 */
export function AffinityScreen() {
  const view = useAffinityView();
  const card = view?.screen === "deck" ? (view.deck.cards[0] as RefineCardData | undefined) : undefined;
  const picture = card?.posterUrl;
  const face = useLook(card && picture ? { id: card.key, pictures: [picture] } : { id: "" });
  const { t } = useTranslation("watchTogether");
  return (
    <SkinProvider face={face}>
      <Affinity />
      {/* Le match prend tout l'écran : on y répond, on n'en part pas. */}
      {view?.screen === "match" ? null : <PageHead title={t("affinityTitle")} face={face} />}
    </SkinProvider>
  );
}

function Affinity() {
  const { t } = useTranslation("watchTogether");
  const view = useAffinityView();
  const { back } = useScreenBack();
  const room = usePageHeadRoom();
  const focused = useIsFocused();
  const open = view?.open === true;

  useEffect(() => {
    if (!readRoom().affinity?.open) void askAffinity({ type: "open" });
    return () => { if (readRoom().affinity?.open) void askAffinity({ type: "quit" }); };
  }, []);

  // Refermée (à deux, l'autre est parti ; un match se lance) : cette page n'a plus d'objet. Le film, lui, prend sa place.
  const was = useRef(false);
  useEffect(() => {
    if (open) was.current = true;
    else if (was.current && focused) {
      was.current = false;
      back();
    }
  }, [open, focused, back]);

  if (view && !view.available) {
    return (
      <ScreenScroll contentContainerStyle={{ paddingTop: room }}>
        <Gutter style={{ paddingTop: 40 }}><Message art="mascot" title={t("affinityTitle")} text={t("noGroup")}><Button kind="action" onPress={back}>{t("back")}</Button></Message></Gutter>
      </ScreenScroll>
    );
  }
  if (view?.screen === "match" && view.proposal) return <MatchPage view={view} match={view.proposal} />;
  if (view?.screen === "deck" && view.state) return <AffinityDeck view={view} state={view.state} />;
  return <AffinityKinds view={view} />;
}

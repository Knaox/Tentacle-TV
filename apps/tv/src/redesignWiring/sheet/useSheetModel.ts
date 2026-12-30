import { useCallback, useMemo } from "react";
import { useTranslation } from "react-i18next";
import { useJellyfinClient } from "@tentacle-tv/api-client";
import { sheetLibraryId, type CardSheetTarget } from "../../components/cards/actions/cardSheetTarget";
import type { ActionSheetViewProps, SheetActionKind } from "../../redesign/screens/sheet/ActionSheetView";
import { useCardActions } from "../cards/useCardActions";
import { showNotice } from "../overlays/transientNotice";
import { sheetHeader } from "./sheetHeader";
import { sheetRows } from "./sheetRows";
import { useSheetToast } from "./useSheetToast";

/**
 * Ce que le volet reçoit, résolu comme sur toutes les plateformes
 * (`cards/useCardActions`) : le modèle partagé du survol, les bascules, la
 * lecture, la note et les gestes. Le volet en tire ses lignes par `sheetRows`.
 * Les bascules, la note et « Ne plus me proposer » d'un titre de la
 * bibliothèque le laissent ouvert, et il dit ce qu'il vient de faire ; lire, la
 * fiche, le refus d'une recommandation et le filtre le ferment (`onLeave`).
 */

export interface SheetModelInput {
  target: CardSheetTarget;
  /** Un filtre de plateformes est actif : « Toutes les plateformes » suit (recommandations). */
  providerFilterActive: boolean;
  onClose: () => void;
}

export function useSheetModel({ target, providerFilterActive, onClose }: SheetModelInput): ActionSheetViewProps {
  const { t } = useTranslation();
  const client = useJellyfinClient();
  const { toast, say } = useSheetToast();
  const { face, overlay, states, play, rating, dismissable, onAction: act, onRate: rate } = useCardActions(target, { onLeave: onClose });

  const year = target.kind === "reco" ? target.item.year : null;
  const header = useMemo(() => sheetHeader(client, face, t, year), [client, face, t, year]);
  const actions = useMemo(
    () => sheetRows({ overlay, states, play, inLibrary: sheetLibraryId(target) !== null, dismissable, providerFilterActive }, t),
    [overlay, states, play, target, dismissable, providerFilterActive, t],
  );

  const reco = target.kind === "reco";
  const onAction = useCallback((kind: SheetActionKind) => {
    act(kind);
    if (kind === "watchlist" || kind === "favorite" || kind === "watched") say(t(`cards:sheet.${kind}${states[kind] ? "Off" : "On"}`));
    else if (kind !== "dismiss") return;
    else if (reco) showNotice({ kind: "success", title: t("cards:sheet.dismissed") });
    else say(t("cards:sheet.dismissed"));
  }, [act, say, t, states, reco]);
  const current = rating?.current ?? null;
  const onRate = useCallback((score: number | null) => {
    // « Retirer la note » est toujours là : sans note posée, rien ne part au serveur.
    if (score !== null || current !== null) rate(score);
    say(score === null ? t("cards:sheet.ratingRemoved") : t("cards:sheet.rated", { score }));
  }, [rate, current, say, t]);

  return { header, actions, rating, toast, onAction, onRate };
}

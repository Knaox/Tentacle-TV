import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { Modal } from "react-native";
import { useTranslation } from "react-i18next";
import { useQuery } from "@tanstack/react-query";
import { loadTitleState, tentacleApiFetch, titleStateQueryKey, useMyTitles } from "@tentacle-tv/api-client";
import type { TitleState } from "@tentacle-tv/shared";
import { ABSENT_SHEET_ENTRY_WAIT_MS, absentSheetEntry, isAdvancing, panelBackLayers, panelPresented, sheetNeedsClose } from "@tentacle-tv/tv-core";
import { withMenuIntent } from "../../platform/input";
import { useSheetFocus } from "../../platform/tvos/panels/sheetFocus";
import { FocusBindingProvider } from "../../redesign/focus/focusBinding";
import { ActionSheetView, type SheetActionKind, type SheetActionModel } from "../../redesign/screens/sheet/ActionSheetView";
import { useBackLayers } from "../back/BackScope";
import { tvPosterUri } from "../cards/absentCards";
import { useFocusStore } from "../../platform/tvos/focus/focusStore";
import { absentOf } from "./absentStates";
import type { AbsentTitle } from "./absentTitle";
import { useArrivals, useLiveRefresh } from "./liveRequests";
import { useAppActive } from "./useAppActive";
import type { VigieGate } from "./useVigieGate";

/**
 * Le volet d'un titre ABSENT (appui maintenu, garde Vigie ouverte) :
 * celui des cartes (`ActionSheetView`), sans investissement de plus —
 * l'affiche, le titre, l'année et où il en est, puis « Demander » quand
 * l'extension l'offre et que le compte ne l'a pas déjà fait. Pas de note : un
 * titre absent n'a pas de fiche à noter ici. Demandé par le compte : son
 * affiche arrive comme sur sa carte, en direct (`header.arrival`).
 *
 * Il ne se présente qu'une fois l'état du titre SU (le plus souvent déjà là :
 * la carte l'a lu pour son badge) — dans une `Modal`, rien ne déplace plus le
 * focus après coup ; un filet le présente quand même (tv-core
 * `absentSheetEntry`). Menu ferme ; sans rien à demander, une ligne « Fermer » porte le focus ; « Demander » referme et
 * fait le geste d'OK (`onRequest`).
 *
 * Un titre RECOMMANDÉ (`onDismiss`) garde « Ne plus me proposer » après la
 * demande, comme le panneau d'une recommandation de la bibliothèque : il
 * referme, puis le refus part (le titre quitte les recommandations).
 */

const fetcher = (url: string) => tentacleApiFetch(url);

interface Props {
  gate: VigieGate;
  title: AbsentTitle;
  onRequest: (title: AbsentTitle) => void;
  /** Une recommandation : « Ne plus me proposer ». */
  onDismiss?: (title: AbsentTitle) => void;
  onClose: () => void;
}

export function AbsentSheetRedesign({ gate, title, onRequest, onDismiss, onClose }: Props) {
  const { t } = useTranslation();
  const { provider, lang } = gate;
  const { titles: mine, updatedAt } = useMyTitles(provider, lang);
  const arrivals = useArrivals();
  const appActive = useAppActive();
  const query = useQuery({
    queryKey: titleStateQueryKey(provider, lang, title.key),
    queryFn: () => loadTitleState(provider, title.key, lang, fetcher),
    staleTime: 60_000,
    retry: 1,
  });
  const state = (query.data ?? null) as TitleState | null;
  const own = mine?.find((m) => m.key === title.key);
  const arrived = !own && arrivals.has(title.key);
  useLiveRefresh(gate, appActive && own !== undefined && isAdvancing(own.state));

  const header = useMemo(() => {
    const status = absentOf(t, own, state, { at: updatedAt, live: appActive }, arrived);
    return {
      title: title.title,
      subtitle: [title.year ? String(title.year) : null, status.label].filter(Boolean).join(" · "),
      imageUri: tvPosterUri(title.imageUrl),
      arrival: status.arrival,
    };
  }, [t, own, state, title, updatedAt, appActive, arrived]);

  const offer = own || arrived ? null : state?.request ?? null;
  const dismissable = onDismiss !== undefined;
  const actions = useMemo<SheetActionModel[]>(
    () => [
      ...(offer ? [{ kind: "request" as const, name: offer.label, label: offer.label }] : []),
      ...(dismissable ? [{ kind: "dismiss" as const, name: t("cards:dismiss"), label: t("cards:dismiss") }] : []),
    ],
    [offer, dismissable, t],
  );

  // Fermer, c'est d'abord jouer la sortie ; `onClose` ne part qu'à sa fin.
  const [closing, setClosing] = useState(false);
  const after = useRef<(() => void) | null>(null);
  const requestClose = useCallback(() => setClosing(true), []);
  // Une couche « menu » de la pile du Retour : la Modal reçoit Menu elle-même
  // (`onRequestClose`), mais l'écran sait qu'un menu est ouvert.
  useBackLayers(panelBackLayers("absent", closing), { close: requestClose });
  const closed = useCallback(() => {
    onClose();
    after.current?.();
  }, [onClose]);
  const onAction = useCallback((kind: SheetActionKind) => {
    if (kind === "request") after.current = () => onRequest(title);
    else if (kind === "dismiss" && onDismiss) after.current = () => onDismiss(title);
    else return;
    setClosing(true);
  }, [onRequest, onDismiss, title]);

  const focus = useFocusStore();
  const [waited, setWaited] = useState(false);
  useEffect(() => {
    const timer = setTimeout(() => setWaited(true), ABSENT_SHEET_ENTRY_WAIT_MS);
    return () => clearTimeout(timer);
  }, []);
  const known = query.isFetched || query.isError;
  const entry = useRef<string | null>(null);
  if (entry.current === null) entry.current = absentSheetEntry(actions, known, waited);
  const bind = useSheetFocus(focus, { rating: null, actions, entry: entry.current });

  // Menu dans la Modal passe par l'entrée unique, puis ferme.
  const onMenu = useMemo(() => withMenuIntent(requestClose), [requestClose]);

  return (
    <Modal visible={panelPresented(entry.current)} transparent animationType="none" onRequestClose={onMenu}>
      <FocusBindingProvider bind={bind}>
        <ActionSheetView header={header} actions={actions} rating={null} closeRow={sheetNeedsClose(entry.current)} onAction={onAction} onClose={requestClose} closing={closing} onClosed={closed} />
      </FocusBindingProvider>
    </Modal>
  );
}

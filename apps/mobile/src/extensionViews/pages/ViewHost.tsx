/** Autour d'une vue ouverte : ses gestes, et les feuilles qu'ils ouvrent (confirmer, noter, les gestes d'un élément, une autre vue). */
import { memo, useCallback, useEffect, useMemo, type ReactNode } from "react";
import { Sheet } from "@/kit/shell";
import { ViewScopeProvider } from "../act/ViewScope";
import { useActs } from "../act/useActs";
import { ConfirmSheet } from "../sheets/ConfirmSheet";
import { HeldSheet } from "../sheets/HeldSheet";
import { RateSheet } from "../sheets/RateSheet";
import { ViewSheetBody } from "../sheets/ViewSheetBody";
import type { ViewAddress } from "../types";
import type { OpenView } from "../view/useView";

interface ViewHostProps {
  address: ViewAddress;
  view: OpenView;
  place: "page" | "sheet" | "slot";
  close?: (done: boolean) => void;
  /** Une vue à ouvrir en feuille par-dessus, une fois (un lien profond). */
  arrival?: ViewAddress | null;
  children: ReactNode;
}

export const ViewHost = memo(function ViewHost({ address, view, place, close, arrival, children }: ViewHostProps) {
  const { scope, confirming, settle, rating, rated, sheet, openSheet } = useActs({ address, view, place, close });
  useEffect(() => { if (arrival) openSheet(arrival); }, [arrival, openSheet]);
  const { refresh } = view;
  const closeSheet = useCallback((done: boolean) => { openSheet(null); if (done) void refresh(true); }, [openSheet, refresh]);
  const away = useCallback(() => openSheet(null), [openSheet]);
  const sheetAddress = useMemo(() => sheet, [sheet]);
  return (
    <ViewScopeProvider value={scope}>
      {children}
      <HeldSheet />
      <ConfirmSheet pending={confirming} onSettle={settle} />
      <RateSheet rating={rating} onClose={rated} />
      <Sheet visible={sheetAddress !== null} onClose={away}>
        <ViewSheetBody address={sheetAddress} close={closeSheet} />
      </Sheet>
    </ViewScopeProvider>
  );
});

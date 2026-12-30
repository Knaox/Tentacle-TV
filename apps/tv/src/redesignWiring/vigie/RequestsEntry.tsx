import { memo, useCallback, useMemo } from "react";
import { useTranslation } from "react-i18next";
import { useIsFocused } from "@react-navigation/native";
import type { NavAccessory } from "../../redesign/nav/NavRail";
import { goToRailPage } from "../../platform/tvos/back/railNavigate";
import { REQUESTS_DOCK_HEIGHT, RequestsDock } from "../../redesign/requests/RequestsDock";
import { useMyRequests } from "./useMyRequests";
import { useVigieGate, type VigieGate } from "./useVigieGate";

/**
 * « Mes demandes » dans la barre, celles faites depuis une TV (`useMyRequests`).
 * LE point d'entrée de cette fonction de Vigie dans la barre
 * (`useRedesignScreen`, une ligne) : une entrée du bloc du profil, ou rien.
 * Garde fermée (pas de Vigie à jour, compte sans droit) : `null`, aucune
 * requête des demandes, aucune place réservée. Ouverte : l'entrée, TOUJOURS là,
 * avec le nombre de demandes en cours quand il y en a ; OK ouvre leur page (route `Requests`).
 */
export function useRequestsAccessory(): NavAccessory | null {
  const gate = useVigieGate();
  const screenFocused = useIsFocused();
  return useMemo(
    () => (gate ? { height: REQUESTS_DOCK_HEIGHT, node: <RequestsEntry gate={gate} active={screenFocused} /> } : null),
    [gate, screenFocused],
  );
}

const RequestsEntry = memo(function RequestsEntry({ gate, active }: { gate: VigieGate; active: boolean }) {
  const { t } = useTranslation("requests");
  const { titles } = useMyRequests(gate, { watching: false, active });
  const openPage = useCallback(() => goToRailPage({ name: "Requests" }), []);
  return <RequestsDock label={t("dockLabel")} count={titles?.length ?? 0} onSelect={openPage} />;
});

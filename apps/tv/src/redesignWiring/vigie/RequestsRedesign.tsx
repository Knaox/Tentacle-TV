import { useCallback, useMemo, useRef } from "react";
import { useTranslation } from "react-i18next";
import { useIsFocused } from "@react-navigation/native";
import type { MyTitle } from "@tentacle-tv/shared";
import { RAIL_REQUESTS_KEY, requestsAfterLeave, requestsEntryKey } from "@tentacle-tv/tv-core";
import { railNavigate } from "../../navigation/railNavigate";
import { RequestsView } from "../../redesign/screens/requests/RequestsView";
import { showNotice } from "../overlays/transientNotice";
import { RedesignScreen } from "../screen/RedesignScreen";
import { useRedesignScreen } from "../screen/useRedesignScreen";
import { requestItemModel } from "./requestModels";
import { useMyRequests } from "./useMyRequests";
import { useVigieGate } from "./useVigieGate";

/**
 * « Mes demandes » (Apple TV, Android TV) : une page de la barre, sur le
 * contrat `titles.mine` d'une extension de demandes — jamais sur son nom.
 *
 * EN DIRECT (`useMyRequests`, `watching`) : l'affiche et le pour cent avancent
 * d'une seconde à l'autre tant que la page est devant ; une demande arrivée
 * prend toute sa couleur, puis sort. Le focus — tv-core `nav/railRequests.ts` :
 * la première demande à l'arrivée ; celle qui quitte la liste sous le focus le
 * rend à la suivante. OK sur une demande dit qu'elle paraîtra là, rien d'autre :
 * il n'y a rien à lui faire depuis la TV. La garde qui se ferme (l'extension
 * retirée, le droit perdu) laisse la page vide, avec sa sortie.
 */
const NONE: MyTitle[] = [];
const goHome = () => railNavigate("Home");

export function RequestsRedesign() {
  const { t } = useTranslation();
  const gate = useVigieGate();
  const { titles, reading } = useMyRequests(gate, { watching: true, active: useIsFocused() });
  const known = gate === null ? NONE : titles;
  const items = useMemo(() => known?.map((title) => requestItemModel(title, t, reading)) ?? null, [known, t, reading]);
  // Vide, la page n'a que sa sortie : l'entrée ne change qu'avec la première demande.
  const entryKey = requestsEntryKey(items && items.map((item) => item.key));
  const screen = useRedesignScreen({ railKey: RAIL_REQUESTS_KEY, entryKey });

  // Une demande arrivée se montre, puis quitte la liste : le focus qu'elle avait va à la suivante.
  const { focus } = screen;
  const before = useRef<readonly string[]>([]);
  const onShownKeys = useCallback((keys: string[]) => {
    const target = requestsAfterLeave({ before: before.current, after: keys, lastFocusedKey: focus.lastFocusedKey() });
    before.current = keys;
    if (target) focus.claim(target);
  }, [focus]);

  const onPressRow = useCallback(() => showNotice({ kind: "info", title: t("requests:willAppear") }), [t]);
  const empty = useMemo(() => ({ message: t("requests:empty"), actionLabel: t("common:browseLibraries") }), [t]);
  return (
    <RedesignScreen screen={screen}>
      <RequestsView
        nav={screen.nav}
        title={t("requests:dockLabel")}
        note={t("requests:panelNote")}
        items={items}
        loadingText={t("requests:loading")}
        empty={empty}
        onEmptyAction={goHome}
        onPressRow={onPressRow}
        onShownKeys={onShownKeys}
      />
    </RedesignScreen>
  );
}

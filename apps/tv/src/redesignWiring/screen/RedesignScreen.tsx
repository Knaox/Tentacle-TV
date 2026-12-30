import type { ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { PageHold } from "../../redesign/focus/FocusAnchor";
import { FocusBindingProvider } from "../../redesign/focus/focusBinding";
import { RowRewindProvider } from "../../redesign/rows/rowRewindPort";
import { RailBridges } from "../../platform/tvos/back/RailBridges";
import { RailShortcuts } from "../../platform/tvos/back/RailShortcuts";
import { useRailGroup } from "../../platform/tvos/back/railGroup";
import { NavMenuModal } from "../nav/NavMenuModal";
import { useRailBackLayers } from "./useRailBackLayers";
import type { RedesignScreenModel } from "./useRedesignScreen";

/**
 * Le cadre d'un écran refondu avec navigation. Il pose :
 *
 * - le PORT du focus (`FocusBindingProvider`) sur le magasin de l'écran : les
 *   cibles de la vue y inscrivent leur nœud et leur focus ;
 * - l'ANCRE d'une page qui n'a rien à viser (`PageHold`) : il y a toujours une
 *   cible, sans quoi Retour, en premier geste, fermerait l'app ;
 * - les couches du RETOUR de l'écran (`useRailBackLayers`) dans la pile de la
 *   portée (`BackScope`) : sur une page du rail, le rail s'ouvre, puis
 *   Réglages, puis la sortie ; l'organisation du rail s'annule et se ferme ;
 * - les PONTS entre navigation et contenu (`RailBridges`), et les RACCOURCIS
 *   de la navigation vers le profil (`RailShortcuts`) — les applicateurs tvOS
 *   (`platform/tvos/back/`) des règles de tv-core (`nav/railShortcuts`) ;
 * - le menu d'appui long d'une entrée (`NavMenuModal`, une Modal : son Menu
 *   part dans `onRequestClose`) ;
 * - le port des RANGÉES qui reviennent au début (`rowRewindPort`), quand
 *   l'écran en a (`rewindRows`).
 */
export function RedesignScreen({ screen, children }: { screen: RedesignScreenModel; children: ReactNode }) {
  useRailBackLayers(screen);
  // Le groupe du rail, lié avant que la vue (et son NavRail) ne se rende.
  useRailGroup(screen.focus);
  return (
    <View style={styles.fill}>
      <FocusBindingProvider bind={screen.focus.binder}>
        <RowRewindProvider value={screen.rows?.port ?? null}>
          <PageHold anchored={screen.anchored}>{children}</PageHold>
        </RowRewindProvider>
        <NavMenuModal arrange={screen.arrange} focus={screen.focus} />
      </FocusBindingProvider>
      <RailBridges
        focus={screen.focus}
        railFocused={screen.railFocused}
        railKey={screen.railKey}
        contentKey={screen.contentKey}
        railGeometry={screen.railGeometry}
      />
      <RailShortcuts
        focus={screen.focus}
        railFocused={screen.railFocused}
        heldKey={screen.arrange.heldKey}
        railGeometry={screen.railGeometry}
      />
    </View>
  );
}

const styles = StyleSheet.create({
  fill: { flex: 1 },
});

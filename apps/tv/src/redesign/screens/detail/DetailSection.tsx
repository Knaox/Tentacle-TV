import { createContext, memo, useContext, type ReactNode } from "react";
import { StyleSheet } from "react-native";
import { TV_STAGE } from "@tentacle-tv/theme";
import { DETAIL_ANCHOR_TOP, type DetailSection as SectionKey } from "@tentacle-tv/tv-core";
import { FocusSection, type FocusSectionReveal } from "../../focus/FocusSection";
import { useStagedMount } from "../../motion/useStagedMount";

/**
 * Un bloc de la fiche, sous l'en-tête : une rangée, et le générique au-dessus
 * d'elle quand elle est la première à le suivre (`detailPlan`). Quand le focus y
 * entre, la page s'y ANCRE — son haut à `DETAIL_ANCHOR_TOP` —, en un seul
 * mouvement (`FocusSection`) : on lit donc le générique en passant.
 *
 * Dans une page qui ARRIVE (`SectionStage`), les blocs se montent après
 * l'entrée de la page, un par image, dans l'ordre : ils sont encore sous le
 * bord. `eager` : le premier, dont le haut affleure au pied de l'écran.
 */
const ANCHOR: FocusSectionReveal = { mode: "anchor", top: DETAIL_ANCHOR_TOP };

/** Les blocs qu'une fiche peut porter. */
const RANKS = 4;

/** Les rangs libérés (`useStagedMount`) ; hors d'une page qui arrive, tous. */
const SectionStageContext = createContext(Number.POSITIVE_INFINITY);

/** Une page qui arrive : le contenu de ses blocs se monte après son entrée. */
export function SectionStage({ children }: { children: ReactNode }) {
  const released = useStagedMount(RANKS);
  return <SectionStageContext.Provider value={released}>{children}</SectionStageContext.Provider>;
}

export const DetailSection = memo(function DetailSection({ section, rank, tight = false, lead, onLayout, children }: {
  section: SectionKey;
  /** Sa place dans la page : l'ordre des montages. */
  rank: number;
  /** Il suit une rangée qui garde déjà l'écart sous elle (`OpenRow`). */
  tight?: boolean;
  /** Le générique, là tout de suite : il affleure au pied du premier écran. */
  lead?: ReactNode;
  onLayout: (section: SectionKey, y: number, height: number) => void;
  children: ReactNode;
}) {
  const shown = rank < useContext(SectionStageContext);
  return (
    <FocusSection
      reveal={ANCHOR}
      style={tight ? undefined : styles.section}
      onLayout={(event) => onLayout(section, event.nativeEvent.layout.y, event.nativeEvent.layout.height)}
    >
      {lead}
      {shown ? children : null}
    </FocusSection>
  );
});

const styles = StyleSheet.create({
  section: { marginTop: TV_STAGE.row.spacing },
});

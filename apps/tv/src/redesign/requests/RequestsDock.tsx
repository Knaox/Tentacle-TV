import { memo } from "react";
import { RAIL_REQUESTS_KEY, navKeyOf } from "@tentacle-tv/tv-core";
import { TV_STAGE } from "@tentacle-tv/theme";
import { NavItem } from "../nav/NavItem";
import { useNavFrame } from "../nav/navFrame";

/**
 * « Mes demandes » dans la barre (Vigie) : une entrée comme les autres, au
 * sablier, juste au-dessus de « Changer de profil » — l'accessoire du bloc du
 * profil (`NavRailProps.accessory`). Barre ouverte, le nombre de demandes en
 * cours à droite ; sans demande, rien. Elle porte le dégradé quand la page des
 * demandes est à l'écran (`activeKey`). Aucun appui maintenu : elle ne
 * s'organise pas.
 *
 * Clé de focus : `nav:Requests`.
 */

export const REQUESTS_DOCK_KEY = navKeyOf(RAIL_REQUESTS_KEY);
/** La hauteur déclarée à la barre : une entrée. */
export const REQUESTS_DOCK_HEIGHT = TV_STAGE.nav.itemHeight;
/** Le rang de son libellé quand la barre s'ouvre : après les pages. */
const RANK = 10;

export const RequestsDock = memo(function RequestsDock({ label, count, onSelect }: {
  /** « Mes demandes ». */
  label: string;
  /** Les demandes en cours. */
  count: number;
  onSelect?: () => void;
}) {
  const { activeKey } = useNavFrame();
  return (
    <NavItem itemKey={RAIL_REQUESTS_KEY} label={label} badge={count > 0 ? String(count) : null} icon="hourglass" active={activeKey === RAIL_REQUESTS_KEY} outlined rank={RANK} onSelect={onSelect} />
  );
});

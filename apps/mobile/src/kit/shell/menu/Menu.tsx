/**
 * `<Menu>` : un menu de verre qui sort du bouton touché, et y retourne. Il se déclare à côté de son bouton ; la coquille le pose
 * au-dessus de tout, avec la peau de l'écran.
 *
 *   const button = useRef<View>(null);
 *   <RoundButton ref={button} … onPress={() => setOpen(true)} />
 *   <Menu anchor={button} visible={open} onClose={() => setOpen(false)} title="Trier par" items={[…]} />
 *
 * Quelques gestes ou un choix. Ce qui se lit, se règle ou s'écrit va dans une `Sheet`.
 */
import { useCallback, useEffect, useLayoutEffect, useMemo, useState, type ReactNode, type RefObject } from "react";
import type { View } from "react-native";
import { LentSkin, useSkinLoan } from "../../theme";
import { useOpenerTheme } from "../sheet/openerTheme";
import { claimSheetId, orphanSheet, putSheet } from "../sheet/sheetStore";
import { MenuRows } from "./MenuRows";
import type { MenuItem } from "./menuTypes";

export interface MenuProps {
  /** Le bouton : une vue du kit, par son `ref`. */
  anchor: RefObject<View | null>;
  visible: boolean;
  onClose: () => void;
  /** Ce qu'on y trouve, en petit au-dessus des lignes. Un menu de deux gestes évidents s'en passe. */
  title?: string;
  /** Pour VoiceOver, quand le titre ne s'écrit pas. */
  label?: string;
  items: readonly MenuItem[];
}

export function Menu({ anchor, visible, onClose, title, label = title, items }: MenuProps) {
  const [id] = useState(claimSheetId);
  const loan = useSkinLoan();
  const themed = useOpenerTheme();
  const skin = useCallback((node: ReactNode) => themed(<LentSkin loan={loan}>{node}</LentSkin>), [themed, loan]);
  const placement = useMemo(() => ({ anchor }), [anchor]);

  const pick = useCallback((item: MenuItem) => {
    if (!item.stays) onClose();
    item.onPress();
  }, [onClose]);
  const content = useMemo(() => <MenuRows title={title} items={items} onPick={pick} />, [title, items, pick]);
  useLayoutEffect(() => {
    putSheet({ id, visible, placement, skin, label, onClose, content });
  }, [id, visible, placement, skin, label, onClose, content]);
  useEffect(() => () => orphanSheet(id), [id]);
  return null;
}

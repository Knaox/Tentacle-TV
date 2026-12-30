import { useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { NAV_MENU_PREFIX, RAIL_MENU_ACTIONS, railMenuEntry, railMenuItems, type RailMenuAction } from "@tentacle-tv/tv-core";
import type { IconName } from "../../redesign/icons/Icon";
import { FadingModal } from "../../redesign/motion/FadingModal";
import { NavEntryMenu, type NavMenuItem } from "../../redesign/nav/NavEntryMenu";
import { withMenuIntent } from "../../platform/input";
import { useChoiceEntryClaim } from "../../platform/tvos/panels/choiceEntryClaim";
import { claimAfterModalExit } from "../../platform/tvos/panels/modalExitClaim";
import type { FocusStore } from "../../platform/tvos/focus/focusStore";
import type { NavMenuAction, RailArrange } from "./useRailArrange";

/**
 * Le menu d'organisation d'une entrée, dans une `Modal` : sur tvOS elle a son
 * propre contrôleur, le focus n'en sort pas, et Retour la referme
 * (`onRequestClose`, par l'entrée unique : `withMenuIntent`) sans passer par
 * l'écran — le focus retrouve alors la case de l'entrée, ou celle qui l'a
 * remplacée (après « Masquer », la suivante : on enchaîne). tvOS y focalise
 * l'élément du haut : « Monter », ou la première ligne possible.
 *
 * Ses actions ignorent l'OK qui n'a pas commencé sur elles : le menu s'ouvre
 * sous l'appui long, encore enfoncé.
 */

/** Ce que dit et montre chaque ligne ; l'ordre, les lignes et leur état : tv-core (`railMenuItems`). */
const LINES: Record<RailMenuAction, { label: string; icon: IconName }> = {
  up: { label: "railMenuUp", icon: "arrowUp" },
  down: { label: "railMenuDown", icon: "arrowDown" },
  hide: { label: "railMenuHide", icon: "eyeOff" },
  settings: { label: "railMenuSettings", icon: "settings" },
};

export function NavMenuModal({ arrange, focus }: { arrange: RailArrange; focus: FocusStore }) {
  const { t } = useTranslation("nav");
  const { menu, closeMenu, runMenuAction } = arrange;
  // Posé avant le premier rendu des actions : la garde est lue au rendu.
  useState(() => {
    for (const action of RAIL_MENU_ACTIONS) focus.bind(`${NAV_MENU_PREFIX}${action}`, { phantomPressGuard: true });
  });

  // Android : la Modal (un Dialog) ne focalise rien d'elle-même — la première
  // ligne possible est réclamée, celle que tvOS choisit. À l'ouverture seulement :
  // Monter jusqu'en tête grise la ligne sans déplacer le focus.
  const entry = useRef<string | null>(null);
  if (!menu) entry.current = null;
  else entry.current ??= `${NAV_MENU_PREFIX}${railMenuEntry(menu)}`;
  useChoiceEntryClaim(focus, entry.current);

  // Le dernier menu ouvert : ses lignes restent pendant qu'il s'efface.
  const lastMenu = useRef(menu);
  if (menu) lastMenu.current = menu;
  const shownMenu = lastMenu.current;
  const items = useMemo<NavMenuItem[]>(
    () =>
      shownMenu
        ? railMenuItems(shownMenu).map(({ action, ...state }) => ({ key: action, label: t(LINES[action].label), icon: LINES[action].icon, ...state }))
        : [],
    [shownMenu, t],
  );

  return (
    <FadingModal value={menu} onRequestClose={withMenuIntent(closeMenu)} onExited={() => claimAfterModalExit(focus, arrange.menuReturnKey())}>
      {(_, leaving) => (
        <NavEntryMenu items={items} onPress={leaving ? undefined : (key) => runMenuAction(key as NavMenuAction)} />
      )}
    </FadingModal>
  );
}

import { memo, useCallback } from "react";
import { useTranslation } from "react-i18next";
import { SHEET_ACTIONS_GROUP, SHEET_CLOSE_KEY, sheetActionKey } from "@tentacle-tv/tv-core";
import { FocusGroup } from "../../focus/FocusGroup";
import type { IconName } from "../../icons/Icon";
import { ListRow } from "../../list/ListRow";
import type { SheetActionKind, SheetActionModel } from "./sheetTypes";

/**
 * Les gestes du volet, sous la note (artefact « Mue TV », `panneau`) : des
 * LIGNES, de haut en bas, dans l'ordre du modèle partagé. La lecture ou
 * « Demander » en tête, Ma liste, Favori, Vu, puis les extras. Un état posé
 * remplit son pictogramme ; le nom, lui, ne change pas.
 *
 * Focus (câblage) : groupe `sheet:actions`, gestes `sheet:action:<kind>` ;
 * `sheet:close`, la ligne « Fermer » d'un volet sans note ni geste.
 */

const ICONS: Record<SheetActionKind, IconName> = {
  play: "play",
  request: "plus",
  watchlist: "bookmark",
  favorite: "heart",
  watched: "watched",
  details: "info",
  dismiss: "prohibit",
  offline: "layers",
  providersAll: "filterOff",
};

const Gesture = memo(function Gesture({ action, onAction }: {
  action: SheetActionModel;
  onAction?: (kind: SheetActionKind) => void;
}) {
  const { kind, name, label, detail, active = false } = action;
  const press = useCallback(() => onAction?.(kind), [onAction, kind]);
  return (
    <ListRow
      focusKey={sheetActionKey(kind)}
      icon={ICONS[kind]}
      iconFilled={active}
      title={name}
      note={detail ?? undefined}
      accessibilityLabel={detail ? `${label}, ${detail}` : label}
      onPress={press}
    />
  );
});

export const SheetGestures = memo(function SheetGestures({ actions, closeRow = false, onAction, onClose }: {
  actions: readonly SheetActionModel[];
  /** Ni note ni geste où poser le focus : la ligne « Fermer ». */
  closeRow?: boolean;
  onAction?: (kind: SheetActionKind) => void;
  onClose?: () => void;
}) {
  const { t } = useTranslation();
  return (
    <FocusGroup focusKey={SHEET_ACTIONS_GROUP}>
      {actions.map((action) => (
        <Gesture key={action.kind} action={action} onAction={onAction} />
      ))}
      {closeRow ? <ListRow focusKey={SHEET_CLOSE_KEY} icon="close" title={t("cards:sheet.close")} onPress={onClose} /> : null}
    </FocusGroup>
  );
});

import { memo } from "react";
import { PlayerSheet, SheetColumn } from "../player/PlayerSheet";
import { TRAILER_PANEL_COLUMN, TRAILER_PANEL_PREFIX } from "@tentacle-tv/tv-core";
import type { TrailerPanelModel } from "./trailerTypes";

/**
 * Le panneau d'un choix de la bande-annonce — les sous-titres OU la qualité —
 * dans le volet du grand lecteur (`PlayerSheet`, `SheetColumn` : les mêmes
 * briques, jamais une copie). Une seule liste de choix, ouverte sur celui qui
 * est retenu ; sous le titre, sans rien de focalisable, une phrase dit ce que
 * fait le choix (retenu pour les suivantes, « Auto » qui suit la connexion).
 *
 * Clés : `trailerSubtitles:close` / `trailerQuality:close` (la croix),
 * `<préfixe>:list:<clé>` ; groupes `<préfixe>:panel` et `<préfixe>:back`.
 */

export interface TrailerPanelLabels {
  title: string;
  /** Le mot d'un choix fait par la qualité automatique. */
  auto: string;
  note: string;
}

export const TrailerPanelSheet = memo(function TrailerPanelSheet({
  panel,
  labels,
  onSelect,
  onClose,
}: {
  panel: TrailerPanelModel;
  labels: TrailerPanelLabels;
  onSelect?: (key: string) => void;
  onClose?: () => void;
}) {
  const prefix = TRAILER_PANEL_PREFIX[panel.kind];
  const entry = Math.max(0, panel.options.findIndex((option) => option.selected));
  return (
    <PlayerSheet prefix={prefix} title={labels.title} note={labels.note} entry={entry} onClose={onClose}>
      <SheetColumn options={panel.options} keyPrefix={`${prefix}:${TRAILER_PANEL_COLUMN}`} autoLabel={labels.auto} onSelect={onSelect} />
    </PlayerSheet>
  );
});

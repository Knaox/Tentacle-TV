import { memo } from "react";
import { View } from "react-native";
import { useTranslation } from "react-i18next";
import type { CardSize } from "@tentacle-tv/tv-core";
import { useCardMetrics } from "../../cards/cardSizeMode";
import { useLiquidGlassEnabled } from "../../glass/liquidGlassMode";
import { CardSizeSection } from "./CardSizeSection";
import { LiteModeSection } from "./LiteModeSection";
import { GroupTitle, PanelTitle } from "./settingsParts";
import { ToggleRow } from "./ToggleRow";
import type { SettingsRenderTier } from "./settingsTypes";

/**
 * L'onglet Apparence : la taille des cartes (Apple TV et Android TV —
 * `CardSizeSection`, la valeur lue sur `CardSizeProvider`), puis
 * l'interrupteur Liquid Glass, dans le même sens que le
 * bureau et le mobile — activé par défaut ; coupé, les surfaces passent au
 * verre ENRICHI (plus dense, liseré, reflet) : la barre, juste à côté, le
 * montre aussitôt.
 *
 * La valeur affichée est celle du fournisseur (`useLiquidGlassEnabled`) : la
 * vue ne lit aucun stockage. Branchement : `LiquidGlassProvider` sur la clé
 * `tentacle_liquid_glass` (`LIQUID_GLASS_STORAGE_KEY`), que `onToggle` écrit.
 *
 * Android TV n'a pas Liquid Glass (`liquidGlass` faux) mais le mode Lite
 * (`renderTier`) : l'onglet n'y montre que lui. L'Apple TV n'a pas le mode
 * Lite : rien n'y change.
 */

export const AppearancePanel = memo(function AppearancePanel({ onToggleLiquidGlass, liquidGlass = true, renderTier, onSelectLiteMode, onSelectCardSize, bootSound }: {
  onToggleLiquidGlass?: (next: boolean) => void;
  /** Faux : pas de réglage Liquid Glass (Android TV). */
  liquidGlass?: boolean;
  /** Le mode Lite (Android TV) ; absent : la section n'existe pas. */
  renderTier?: SettingsRenderTier | null;
  onSelectLiteMode?: (mode: SettingsRenderTier["mode"]) => void;
  /** Écrit la taille des cartes de l'appareil (la valeur affichée est celle du fournisseur). */
  onSelectCardSize?: (size: CardSize) => void;
  /** « Son au démarrage » (l'ouverture : trait `brandIntro`) ; absent : la section n'existe pas. */
  bootSound?: { enabled: boolean; onToggle: (next: boolean) => void } | null;
}) {
  const { t } = useTranslation("preferences");
  const liquid = useLiquidGlassEnabled();
  const cardSize = useCardMetrics().size;
  return (
    <View>
      <PanelTitle title={t("sectionAppearance")} />
      <CardSizeSection size={cardSize} onSelect={onSelectCardSize} />
      {renderTier ? <LiteModeSection model={renderTier} onSelectMode={onSelectLiteMode} /> : null}
      {liquidGlass ? (
        <>
          <GroupTitle title={t("effects")} />
          <ToggleRow
            title={t("liquidGlassTitle")}
            description={t("liquidGlassDescription")}
            value={liquid}
            onLabel={t("reglageActive")}
            offLabel={t("reglageDesactive")}
            focusKey="settings:liquidGlass"
            onToggle={onToggleLiquidGlass}
          />
        </>
      ) : null}
      {bootSound ? (
        <>
          <GroupTitle title={t("opening")} />
          <ToggleRow
            title={t("bootSoundTitle")}
            description={t("bootSoundDescription")}
            value={bootSound.enabled}
            onLabel={t("reglageActive")}
            offLabel={t("reglageDesactive")}
            focusKey="settings:bootSound"
            onToggle={bootSound.onToggle}
          />
        </>
      ) : null}
    </View>
  );
});

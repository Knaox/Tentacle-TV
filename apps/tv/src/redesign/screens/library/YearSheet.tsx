import { memo, useCallback } from "react";
import { StyleSheet, Text, View } from "react-native";
import { RoundButton } from "../../controls/RoundButton";
import { useSkin } from "../../skin/SkinProvider";
import { fonts, text } from "../../theme/tokens";
import { FilterSheet } from "./FilterSheet";
import type { FilterSheetHandlers, YearBoundModel, YearSheetModel } from "./libraryTypes";
import { OptionRow } from "./OptionRow";
import { SheetSection } from "./SheetSection";

/**
 * Les années : deux BORNES côte à côte, « De » et « À », chacune réglée par ses
 * flèches — aucun clavier ne monte sans un geste explicite — et, dessous, des
 * décennies toutes faites qui posent les deux bornes d'un coup. Une borne libre
 * s'écrit « — ».
 *
 * Clés de focus : `sheet:from:prev|next`, `sheet:to:prev|next`,
 * `sheet:preset:<index>`.
 */

const ARROW = 60;
/** Les décennies tiennent sous les bornes sans défiler. */
const ROW_HEIGHT = 68;

function Bound({ id, bound, stepLabels, onStep }: {
  id: "from" | "to";
  bound: YearBoundModel;
  stepLabels: YearSheetModel["stepLabels"];
  onStep?: (bound: "from" | "to", delta: -1 | 1) => void;
}) {
  const { fill, ink, ink3 } = useSkin();
  return (
    <View style={[styles.bound, { backgroundColor: fill }]}>
      <Text style={[styles.caption, { color: ink3 }]} numberOfLines={1}>{bound.label}</Text>
      <View style={styles.stepper}>
        <RoundButton
          icon="chevronLeft"
          label={stepLabels.previous}
          size={ARROW}
          focusKey={`sheet:${id}:prev`}
          onPress={onStep ? () => onStep(id, -1) : undefined}
        />
        <Text style={[text.d2, { color: bound.set ? ink : ink3 }]} numberOfLines={1}>{bound.value}</Text>
        <RoundButton
          icon="chevronRight"
          label={stepLabels.next}
          size={ARROW}
          focusKey={`sheet:${id}:next`}
          onPress={onStep ? () => onStep(id, 1) : undefined}
        />
      </View>
    </View>
  );
}

export const YearSheet = memo(function YearSheet({
  sheet,
  onSheetOption,
  onSheetClear,
  onSheetApply,
  onYearStep,
}: { sheet: YearSheetModel } & FilterSheetHandlers) {
  const filter = sheet.filter;
  const select = useCallback((id: string) => onSheetOption?.(filter, id), [onSheetOption, filter]);
  return (
    <FilterSheet
      title={sheet.title}
      subtitle={sheet.subtitle}
      applyLabel={sheet.applyLabel}
      clearLabel={sheet.clearLabel}
      onApply={onSheetApply}
      onClear={onSheetClear ? () => onSheetClear(sheet.filter) : undefined}
    >
      <View style={styles.bounds}>
        <Bound id="from" bound={sheet.from} stepLabels={sheet.stepLabels} onStep={onYearStep} />
        <Bound id="to" bound={sheet.to} stepLabels={sheet.stepLabels} onStep={onYearStep} />
      </View>
      <SheetSection title={sheet.presetsTitle}>
        {sheet.presets.map((preset, index) => (
          <OptionRow
            key={preset.id}
            label={preset.label}
            selected={preset.selected}
            mode="radio"
            minHeight={ROW_HEIGHT}
            focusKey={`sheet:preset:${index}`}
            value={preset.id}
            onSelect={onSheetOption ? select : undefined}
          />
        ))}
      </SheetSection>
    </FilterSheet>
  );
});

const styles = StyleSheet.create({
  bounds: { flexDirection: "row", gap: 16 },
  // Le bas laisse la place au libellé de la flèche focalisée.
  bound: { flex: 1, borderRadius: 26, paddingTop: 18, paddingBottom: 54, paddingHorizontal: 20, gap: 12 },
  caption: { ...fonts.text[600], fontSize: 23, lineHeight: 30 },
  stepper: { flexDirection: "row", alignItems: "center", justifyContent: "space-between" },
});

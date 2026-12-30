import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import { FocusTarget } from "../../focus/FocusTarget";
import { Icon } from "../../icons/Icon";
import { SIDE_PANEL_INNER } from "../../panel/SidePanel";
import { FOCUS_INK, FOCUS_WHITE } from "../../skin/skin";
import { useSkin } from "../../skin/SkinProvider";
import { fonts, text } from "../../theme/tokens";
import { FilterSheet } from "./FilterSheet";
import type { FilterSheetHandlers, RatingSheetModel, RatingStop } from "./libraryTypes";

/**
 * La note minimum : une échelle de PALIERS (0 à 10, par demi-point), la
 * valeur retenue écrite en grand au-dessus. Ce qui passe le filtre — du
 * palier retenu jusqu'à 10 — reste allumé sur la piste, à la couleur vive.
 *
 * Au focus, un palier passe au blanc et sa valeur s'écrit AU-DESSUS de la
 * piste : les paliers se touchent, et tvOS ne propose plus au focus ce qui est
 * recouvert — rien de ce qu'un palier dessine ne déborde sur ses voisins.
 *
 * Clés de focus : `sheet:stop:<index>`.
 */

const STOP = 64;
const BUBBLE = 76;
/** L'échelle en retrait du volet : la valeur d'un bout n'en déborde pas. */
const SCALE_WIDTH = SIDE_PANEL_INNER - 24;

function Stop({ stop, index, onSelect }: { stop: RatingStop; index: number; onSelect?: (value: number) => void }) {
  return (
    <FocusTarget
      focusKey={`sheet:stop:${index}`}
      onPress={onSelect ? () => onSelect(stop.value) : undefined}
      accessibilityLabel={stop.label}
      style={styles.stop}
    >
      {(focused) => <StopBody stop={stop} focused={focused} whole={Number.isInteger(stop.value)} />}
    </FocusTarget>
  );
}

function StopBody({ stop, focused, whole }: { stop: RatingStop; focused: boolean; whole: boolean }) {
  const { key, ink, ink3 } = useSkin();
  const dot = focused || stop.selected ? styles.dotLarge : whole ? styles.dotWhole : styles.dot;
  return (
    <View>
      <View style={styles.dotBox}>
        <View style={[dot, { backgroundColor: focused ? FOCUS_WHITE : stop.kept ? key : ink3 }]} />
        {focused ? (
          <View style={styles.bubble}>
            <Text style={styles.bubbleText} numberOfLines={1}>{stop.label}</Text>
          </View>
        ) : null}
      </View>
      {whole ? <Text style={[styles.tick, { color: stop.selected ? ink : ink3 }]}>{stop.label}</Text> : null}
    </View>
  );
}

export const RatingSheet = memo(function RatingSheet({
  sheet,
  onSheetClear,
  onSheetApply,
  onRatingSelect,
}: { sheet: RatingSheetModel } & FilterSheetHandlers) {
  const { key, soft, fill2, ink, ink2 } = useSkin();
  const selectedIndex = Math.max(0, sheet.stops.findIndex((stop) => stop.selected));
  const pitch = SCALE_WIDTH / sheet.stops.length;
  return (
    <FilterSheet
      title={sheet.title}
      subtitle={sheet.subtitle}
      applyLabel={sheet.applyLabel}
      clearLabel={sheet.clearLabel}
      onApply={onSheetApply}
      onClear={onSheetClear ? () => onSheetClear(sheet.filter) : undefined}
    >
      <View style={styles.readout}>
        {sheet.readoutValue ? (
          <>
            <Icon name="star" size={64} color={key} filled />
            <Text style={[text.d1, { color: ink }]}>{sheet.readoutValue}</Text>
            <Text style={[text.body, styles.readoutText, { color: ink2 }]}>{sheet.readoutText}</Text>
          </>
        ) : (
          <Text style={[text.d1, { color: ink }]}>{sheet.readoutText}</Text>
        )}
      </View>
      <View style={styles.scale}>
        <View style={[styles.track, { left: pitch / 2, right: pitch / 2, backgroundColor: fill2 }]} />
        <View style={[styles.track, { left: pitch * selectedIndex + pitch / 2, right: pitch / 2, backgroundColor: soft }]} />
        <View style={styles.stops}>
          {sheet.stops.map((stop, index) => (
            <Stop key={stop.value} stop={stop} index={index} onSelect={onRatingSelect} />
          ))}
        </View>
      </View>
    </FilterSheet>
  );
});

const styles = StyleSheet.create({
  readout: { flexDirection: "row", alignItems: "center", gap: 18, height: 150, paddingHorizontal: 20 },
  readoutText: { marginTop: 44 },
  scale: { width: SCALE_WIDTH, alignSelf: "center", marginTop: 48, marginBottom: 12 },
  track: { position: "absolute", top: STOP / 2 - 3, height: 6, borderRadius: 3 },
  stops: { flexDirection: "row" },
  stop: { flex: 1 },
  dotBox: { height: STOP, alignItems: "center", justifyContent: "center" },
  dot: { width: 8, height: 8, borderRadius: 4 },
  dotWhole: { width: 16, height: 16, borderRadius: 8 },
  dotLarge: { width: 28, height: 28, borderRadius: 14 },
  bubble: {
    position: "absolute",
    bottom: STOP - 8,
    left: "50%",
    marginLeft: -BUBBLE / 2,
    width: BUBBLE,
    height: 52,
    borderRadius: 26,
    alignItems: "center",
    justifyContent: "center",
    backgroundColor: FOCUS_WHITE,
  },
  bubbleText: { ...fonts.text[700], fontSize: 28, color: FOCUS_INK },
  // Plus large que son palier : « 10 » tient sur une ligne, centré.
  tick: { ...fonts.text[600], fontSize: 23, marginTop: 6, marginHorizontal: -10, textAlign: "center" },
});

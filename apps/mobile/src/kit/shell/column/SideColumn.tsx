/**
 * La colonne de verre des tablettes : dépliée couché, repliée debout (on la déplie alors par-dessus la
 * page). Tout ce que la barre du téléphone range en cinq onglets y est à plat : listes, bibliothèques,
 * extensions, musique. En bas, ce qui est à soi.
 */
import { memo, useEffect, type ReactNode } from "react";
import { BackHandler, Pressable, ScrollView, StyleSheet, View } from "react-native";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { useTranslation } from "react-i18next";
import Animated, { useAnimatedStyle, useSharedValue } from "react-native-reanimated";
import { TentacleLogo } from "@/components/TentacleLogo";
import { Press } from "../../components/Press";
import { Icon } from "../../icons/Icon";
import { TIME, timeTo } from "../../motion";
import { Txt } from "../../text/Txt";
import { COLUMN_SHADOW, useKitSize, useSkin } from "../../theme";
import { COLUMN, columnWidth } from "../columnGeometry";
import { ModeRow } from "./ModeRow";
import { overButtons } from "../barGeometry";
import { MORPH } from "../morph";
import { MorphGlass } from "../MorphGlass";
import { useShellVeil } from "../ShellMotion";
import { setShell, useShell } from "../shellStore";
import type { ShellMode } from "../ModeSwitch";
import { ColumnRow, type ColumnRowProps } from "./ColumnRow";

export type ColumnItem = Omit<ColumnRowProps, "thin"> & { key: string };
export interface ColumnSection { key: string; title?: string; items: ColumnItem[] }

interface SideColumnProps {
  mode: ShellMode;
  sections: ColumnSection[];
  /** Sous le trait du bas : cet appareil, le groupe, les notifications, moi. */
  foot: (thin: boolean) => ReactNode;
  /** L'état du réseau, quand il y a quelque chose à en dire. */
  status?: ReactNode;
  gone: boolean;
}

/** Repliée, dépliée par-dessus la page, ou en place : ce que voit une page. */
export function useColumnState() {
  const { wide } = useKitSize();
  const open = useShell((s) => s.columnOpen);
  const chosenThin = useShell((s) => s.columnThin);
  const folds = !wide;
  return { folds, open: folds && open, thin: folds ? !open : chosenThin };
}

export const SideColumn = memo(function SideColumn({ mode, sections, foot, status, gone }: SideColumnProps) {
  const { t } = useTranslation("nav");
  const { styles, mode: skinMode } = useSkin();
  const safe = useSafeAreaInsets();
  const { folds, open, thin } = useColumnState();
  const Mini = useShell((s) => s.mini);
  const miniShown = useShell((s) => s.miniShown);
  const veil = useShellVeil();

  const width = columnWidth(thin || open, open);
  const away = useSharedValue(gone ? 1 : 0);
  useEffect(() => { away.value = timeTo(gone ? 1 : 0, TIME.fold); }, [away, gone]);
  const move = useAnimatedStyle(() => ({ transform: [{ translateX: -away.value * (COLUMN.open + COLUMN.margin + 40) }] }));

  const close = () => setShell({ columnOpen: false });
  useEffect(() => {
    if (!open) return undefined;
    const sub = BackHandler.addEventListener("hardwareBackPress", () => { setShell({ columnOpen: false }); return true; });
    return () => sub.remove();
  }, [open]);

  return (
    <>
      {open ? <Pressable style={StyleSheet.absoluteFill} onPress={close} accessibilityRole="button" accessibilityLabel={t("columnFold")} /> : null}
      <Animated.View
        pointerEvents={gone || veil?.active ? "none" : "box-none"}
        accessibilityElementsHidden={gone}
        importantForAccessibility={gone ? "no-hide-descendants" : "auto"}
        style={[StyleSheet.absoluteFill, move]}
      >
      <Animated.View layout={MORPH} style={[st.column, { boxShadow: COLUMN_SHADOW[skinMode], width, top: Math.max(COLUMN.margin, safe.top + 4), bottom: overButtons(safe.bottom) ? safe.bottom + 8 : Math.max(COLUMN.margin, safe.bottom - 8) }]}>
        <MorphGlass radius={COLUMN.radius} weight="tall" />
        <View style={[st.mark, thin && st.markThin]}>
          <Press label={t("home")} onPress={() => sections[0]?.items[0]?.onPress()}><TentacleLogo size={36} /></Press>
          {thin ? null : <Txt kind="strong" lines={1} style={st.name}>Tentacle TV</Txt>}
          <Press
            label={t(thin ? "columnUnfold" : "columnFold")} style={st.fold} hitSlop={4}
            onPress={() => setShell(folds ? { columnOpen: !open } : { columnThin: !thin })}
          >
            <Icon name="rows-regular" size={19} tone="ink3" />
          </Press>
        </View>
        <ModeRow mode={mode} thin={thin} />
        {status ? <View style={st.status}>{status}</View> : null}
        <ScrollView style={st.grow} showsVerticalScrollIndicator={false} accessibilityRole="tablist">
          {sections.map((section) => (
            <View key={section.key}>
              {section.title ? (thin ? <Animated.View style={[st.line, styles.fill.line]} /> : <Txt kind="note" tone="ink3" lines={1} style={st.caption}>{section.title}</Txt>) : null}
              {section.items.map(({ key, ...item }) => (
                <ColumnRow key={key} {...item} thin={thin} onPress={() => { if (open) close(); item.onPress(); }} />
              ))}
            </View>
          ))}
        </ScrollView>
        {/* Dans Octave, la musique a son propre pied sous les pages (`octave/player/dock`). */}
        {Mini && miniShown && mode === "films" ? <View style={st.mini}><Mini layout={thin ? "columnThin" : "column"} /></View> : null}
        <Animated.View style={[st.foot, styles.edge.line]}>{foot(thin)}</Animated.View>
      </Animated.View>
      </Animated.View>
    </>
  );
});

const st = StyleSheet.create({
  column: { position: "absolute", left: COLUMN.margin, borderRadius: COLUMN.radius, paddingTop: 14, paddingHorizontal: 10, paddingBottom: 10 },
  mark: { flexDirection: "row", alignItems: "center", gap: 9, height: 50, paddingHorizontal: 4, paddingBottom: 12 },
  // Une hauteur dite, pas effacée : au premier repli, Fabric gardait celle de la rangée et le bouton passait sous la suite.
  markThin: { flexDirection: "column", height: 94, paddingHorizontal: 0, paddingBottom: 8 },
  name: { flex: 1 },
  fold: { width: 40, height: 40, alignItems: "center", justifyContent: "center" },
  status: { alignItems: "center", paddingBottom: 8 },
  grow: { flex: 1 },
  caption: { paddingHorizontal: 12, paddingTop: 13, paddingBottom: 4 },
  line: { height: 1, marginVertical: 9, marginHorizontal: 10 },
  mini: { height: COLUMN.mini, marginTop: 8 },
  foot: { borderTopWidth: StyleSheet.hairlineWidth, paddingTop: 8, marginTop: 6 },
});

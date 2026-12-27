/**
 * Ce qui flotte au-dessus de la barre du bas, dans une liste : la sélection en cours, ou « Annuler » après un retrait. Une
 * seule pièce de verre à la fois, jamais posée sur une commande.
 */
import { memo, useEffect, useRef, useState, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { FadeInDown, FadeOutDown } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { Button, Glass, Press, RoundButton, Txt, useKitSize } from "@/kit";
import { Menu, useShellInsets } from "@/kit/shell";
import { useCounts } from "@/hooks/useCounts";

/** La place à laisser sous la fin d'une liste. */
export const DOCK_ROOM = 76;

function Dock({ children }: { children: ReactNode }) {
  const insets = useShellInsets();
  const { pad } = useKitSize();
  return (
    <View pointerEvents="box-none" style={[st.lane, { left: insets.left, bottom: insets.bottom + 4 }]}>
      <Animated.View entering={FadeInDown.duration(220)} exiting={FadeOutDown.duration(150)} style={[st.dock, { maxWidth: pad ? 560 : 362 }]}>
        <Glass radius={29} weight="bar" />
        {children}
      </Animated.View>
    </View>
  );
}

export const SelectionDock = memo(function SelectionDock({ count, total, question, onAll, onRemove, onStop, busy }: {
  /** Ce qu'on demande avant de retirer : « Retirer 12 titres de Ma liste ? » */
  question: string;
  count: number; total: number; onAll: () => void; onRemove: () => void; onStop: () => void; busy: boolean;
}) {
  const { t } = useTranslation(["common", "library"]);
  const { counted } = useCounts();
  const all = count > 0 && count === total;
  const bin = useRef<View>(null);
  const [asking, setAsking] = useState(false);
  return (
    <Dock>
      <RoundButton size={42} icon="x-bold" kind="quiet" label={t("common:cancel")} onPress={onStop} />
      <Press label={t(all ? "common:deselectAll" : "common:selectAll")} onPress={onAll} style={st.words}>
        <Txt kind="strong" num lines={1}>{count === 0 ? t("library:selectMany") : t("library:selected", counted(count))}</Txt>
        <Txt kind="note" tone="key" lines={1}>{t(all ? "common:deselectAll" : "common:selectAll")}</Txt>
      </Press>
      <View ref={bin} collapsable={false} style={st.act}>
        <Button size="small" icon="trash-regular" disabled={count === 0} busy={busy} onPress={() => setAsking(true)}>{t("library:removeSelected")}</Button>
      </View>
      <Menu
        anchor={bin} visible={asking} onClose={() => setAsking(false)} title={question}
        items={[{ key: "remove", icon: "trash-regular", title: t("common:removeCount", counted(count)), danger: true, onPress: onRemove }]}
      />
    </Dock>
  );
});

/** Combien de temps « Annuler » reste offert. */
const UNDO_MS = 6000;

/** `text` : ce qui vient de partir ; change avec lui, et le délai repart. */
export const UndoDock = memo(function UndoDock({ text, onUndo, onGone }: { text: string; onUndo: () => void; onGone: () => void }) {
  const { t } = useTranslation("watchlist");
  useEffect(() => {
    const timer = setTimeout(onGone, UNDO_MS);
    return () => clearTimeout(timer);
  }, [text, onGone]);
  return (
    <Dock>
      <View style={[st.words, st.alone]} accessible accessibilityLiveRegion="polite" accessibilityLabel={text}><Txt kind="buttonSmall" lines={2}>{text}</Txt></View>
      <Button size="small" icon="arrow_counter_clockwise-bold" onPress={onUndo} style={st.act}>{t("undo")}</Button>
    </Dock>
  );
});

const st = StyleSheet.create({
  lane: { position: "absolute", right: 0, alignItems: "center", paddingHorizontal: 14 },
  dock: { flexDirection: "row", alignItems: "center", gap: 6, minHeight: 58, width: "100%", paddingHorizontal: 8, borderRadius: 29, boxShadow: "0px 10px 30px 0px rgba(20, 12, 36, 0.16)" },
  words: { flex: 1, paddingVertical: 8 },
  alone: { paddingLeft: 14 },
  act: { marginRight: 4 },
});

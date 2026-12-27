import { useEffect, useRef, useState } from "react";
import { Dimensions, StyleSheet, View } from "react-native";

import { Button, Caption, Gutter, OptionRow, Picture, Title, Txt } from "../..";
import { Menu, Sheet, SheetScroll, type MenuItem } from "../../shell";
import { HARD } from "../hard";

const nothing = () => {};
const MENU: MenuItem[] = [
  { key: "a", icon: "bookmark_simple-regular", title: "Ma liste", onPress: nothing },
  { key: "b", icon: "heart-regular", title: "Mes favoris", note: "Une précision en dessous", onPress: nothing },
  { key: "c", icon: "check_circle-regular", title: "Un choix fait", on: true, onPress: nothing },
  { key: "d", icon: "lock-regular", title: "Éteint", disabled: true, onPress: nothing },
  { key: "e", icon: "trash-regular", title: "Supprimer cette très longue playlist de la bibliothèque", apart: true, danger: true, onPress: nothing },
];

/** Le menu et la feuille de verre, sur les images qui leur sont le plus dures : tout doit s'y lire. */
export function GlassPage() {
  const left = useRef<View>(null);
  const right = useRef<View>(null);
  const low = useRef<View>(null);
  const [open, setOpen] = useState<"left" | "right" | "low" | "sheet" | null>(null);
  const close = () => setOpen(null);
  // Pour un banc, depuis l'inspecteur : `__glass("sheet")`, et `__window(375, 1.35)`, un petit téléphone au texte agrandi.
  useEffect(() => {
    const bench = globalThis as { __glass?: typeof setOpen; __window?: (width: number, fontScale: number) => void };
    bench.__glass = setOpen;
    bench.__window = (width, fontScale) => Dimensions.set({ window: { ...Dimensions.get("window"), width, fontScale } });
  }, []);
  return (
    <Gutter>
      <Caption>Un menu sort de son bouton</Caption>
      <View style={st.row}>
        <View ref={left}><Button size="small" icon="list-regular" onPress={() => setOpen("left")}>À gauche</Button></View>
        <View ref={right}><Button size="small" icon="dots_three-bold" onPress={() => setOpen("right")}>À droite</Button></View>
      </View>
      <Button wide style={st.gap} onPress={() => setOpen("sheet")}>Ouvrir une feuille</Button>
      <View style={st.wall}>
        {HARD.map((hard) => <View key={hard.id} style={st.tile}><Picture source={hard.backdrop ?? hard.poster} shape="wide" name={hard.title} /></View>)}
      </View>
      <View ref={low} style={st.low}><Button size="small" icon="dots_three-bold" onPress={() => setOpen("low")}>En bas</Button></View>
      <Menu anchor={left} visible={open === "left"} onClose={close} title="Mes contenus" items={MENU} />
      <Menu anchor={right} visible={open === "right"} onClose={close} label="Plus d’actions" items={MENU} />
      <Menu anchor={low} visible={open === "low"} onClose={close} title="Mes contenus" items={MENU} />
      <Sheet visible={open === "sheet"} onClose={close} label="Une feuille">
        <SheetScroll>
          <Title size="card">Une feuille de verre</Title>
          <Txt tone="ink3" kind="note" style={st.gap}>Une précision en petit, à l’encre la plus légère : elle doit se lire sur du noir comme sur de la neige.</Txt>
          {MENU.map((item) => <OptionRow key={item.key} title={item.title} note={item.note} icon={item.icon} danger={item.danger} on={item.on} onPress={close} />)}
        </SheetScroll>
      </Sheet>
    </Gutter>
  );
}

const st = StyleSheet.create({
  row: { flexDirection: "row", justifyContent: "space-between" },
  gap: { marginTop: 14 },
  wall: { flexDirection: "row", flexWrap: "wrap", gap: 8, marginTop: 14 },
  tile: { width: "48%" },
  low: { alignSelf: "center", marginTop: 14 },
});

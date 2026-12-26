import { useEffect, useState } from "react";
import { StyleSheet, View } from "react-native";
import { Button, Caption, Field, OptionRow, Title } from "../..";
import { Sheet } from "../sheet/Sheet";
import { SheetScroll } from "../sheet/SheetScroll";

const OPTIONS = ["Ajoutés récemment", "Titre", "Année", "Note", "Durée", "Couleur", "Jamais vus", "Au hasard", "Studio", "Genre", "Pays", "Langue", "Qualité", "Taille"];

let show: ((which: "long" | "field" | "side" | null) => void) | null = null;
/** Pour un banc sans doigt : ouvre une feuille d'ici. */
export const openBenchSheet = (which: "long" | "field" | "side" | null) => show?.(which);

/** Une feuille longue (elle défile, puis se pousse), une avec un champ (elle suit le clavier), une au bord. */
export function BenchSheets() {
  const [open, setOpen] = useState<"long" | "field" | "side" | null>(null);
  useEffect(() => { show = setOpen; return () => { show = null; }; }, []);
  const [on, setOn] = useState(0);
  const [text, setText] = useState("");
  const close = () => setOpen(null);
  return (
    <View style={st.row}>
      <Button onPress={() => setOpen("long")}>Feuille</Button>
      <Button onPress={() => setOpen("field")}>Champ</Button>
      <Button onPress={() => setOpen("side")}>Au bord</Button>
      <Sheet visible={open === "long" || open === "side"} placement={open === "side" ? "side" : "auto"} onClose={close} label="Trier">
        <SheetScroll>
          <Title size="card">Trier</Title>
          {OPTIONS.map((name, i) => <OptionRow key={name} title={name} on={i === on} onPress={() => setOn(i)} />)}
        </SheetScroll>
      </Sheet>
      <Sheet visible={open === "field"} onClose={close} label="Nouvelle liste">
        <SheetScroll>
          <Title size="card">Nouvelle liste</Title>
          <Caption>Son nom</Caption>
          <Field label="Nom" value={text} onChange={setText} />
          <Button kind="action" wide onPress={close}>Créer</Button>
        </SheetScroll>
      </Sheet>
    </View>
  );
}

const st = StyleSheet.create({ row: { flexDirection: "row", gap: 10, marginTop: 10 } });

import { useState } from "react";
import { StyleSheet, View } from "react-native";

import { Button, Chips, ColorRibbon, GiantTitle, Grid, Gutter, PosterCard, RoundButton, Txt, useKitSize } from "../..";
import { FILMS } from "../demo";
import { DEMO_RIBBON } from "../demoRibbon";

const KINDS = [{ key: "films", label: "Films" }, { key: "courts", label: "Courts métrages" }, { key: "series", label: "Séries" }] as const;
const MANY = [...FILMS, ...FILMS].map((film, i) => ({ ...film, key: `${film.id}${i}` }));

export function LibraryPage() {
  const { pad } = useKitSize();
  const [kind, setKind] = useState<(typeof KINDS)[number]["key"]>("films");
  const [marked, setMarked] = useState<string | null>(null);
  const name = KINDS.find((one) => one.key === kind)!.label;
  return (
    <Gutter>
      {pad ? null : <View style={st.kinds}><Chips options={KINDS} value={kind} onChange={setKind} label="Bibliothèque" /></View>}
      <GiantTitle size="film" max={pad ? 150 : 108}>{name}</GiantTitle>
      <Txt tone="ink2" num style={st.count}>19 titres, 20 h 18 en tout</Txt>
      <View style={st.tools}>
        <Button size="small" icon="shuffle-regular">Au hasard</Button>
        <View style={st.grow} />
        <Button size="small" icon="palette-fill">Couleur</Button>
        <RoundButton size={36} icon="magnifying_glass-regular" label="Rechercher ici" />
      </View>
      {pad ? <ColorRibbon colors={DEMO_RIBBON} height={64} radius={16} style={st.ribbon} label="Parcourir par couleur" /> : null}
      <View style={pad ? null : st.beside}>
        <Grid items={MANY} keyOf={(film) => film.key} render={(film, cell) => (
          <PosterCard bare width={cell} title={film.title} rating={film.rating} seen={film.seen} picture={film.poster as never} marked={marked === film.key} onPress={() => setMarked(film.key)} />
        )} />
      </View>
    </Gutter>
  );
}

const st = StyleSheet.create({
  kinds: { marginBottom: 14 },
  count: { marginTop: 8 },
  tools: { flexDirection: "row", gap: 8, marginTop: 16, marginBottom: 18 },
  grow: { flex: 1 },
  ribbon: { marginBottom: 22 },
  beside: { flexDirection: "row" },
});

import { useState } from "react";
import { StyleSheet, View } from "react-native";

import { Button, GiantTitle, Grid, Gutter, INK, Panel, Press, Ring, Segmented, Slider, Tag, Title, Txt, type SkinFace } from "../..";
import { HUES } from "../demo";
import { SAMPLE_FACES } from "../sampleFaces";
import type { PageProps } from ".";

const NAMES: Record<string, string> = { ink: "Encre", lagoon: "Lagon", abyss: "Abysse", moss: "Mousse", gold: "Or noir", ember: "Braise", cherry: "Cerise", silver: "Argent" };
const THEMES = [INK, ...SAMPLE_FACES].filter((face) => face.id in NAMES);
const FILMS = [{ key: "keep", label: "Mon thème" }, { key: "blend", label: "Mélanger" }, { key: "take", label: "Les siennes" }] as const;

export function ColorsPage({ skin, onSkin }: PageProps) {
  const [film, setFilm] = useState<(typeof FILMS)[number]["key"]>("blend");
  const [mix, setMix] = useState({ ground: 298, key: 330, chroma: 68, light: 77 });
  return (
    <Gutter>
      <GiantTitle size="page">Vos couleurs</GiantTitle>
      <Txt tone="ink2" style={st.lead}>La couleur de l’app au repos, sur cet appareil.</Txt>
      <Grid columns={4} min={150} items={THEMES} keyOf={(face) => face.id} render={(face, cell) => <Tile face={face} width={cell} on={face.id === skin} onPress={() => onSkin(face.id)} />} />
      <Panel loose style={st.panel}>
        <View style={st.pair}>
          <Mixer name="Fond" value={mix.ground} max={359} track={HUES} onChange={(ground) => setMix({ ...mix, ground })} />
          <Mixer name="Couleur vive" value={mix.key} max={359} track={HUES} onChange={(key) => setMix({ ...mix, key })} />
        </View>
        <View style={st.pair}>
          <Mixer name="Intensité" value={mix.chroma} max={100} onChange={(chroma) => setMix({ ...mix, chroma })} />
          <Mixer name="Éclat" value={mix.light} min={70} max={93} onChange={(light) => setMix({ ...mix, light })} />
        </View>
        <View style={st.code}>
          <Tag style={st.tag}>{`mue-${mix.ground}-${mix.chroma}-${mix.key}-150-${mix.light}`}</Tag>
          <Button size="small" icon="share_network-regular">Partager</Button>
        </View>
      </Panel>
      <Title size="section" style={st.film}>Quand un film est à l’écran</Title>
      <Txt tone="ink2" style={st.explain}>« Mélanger » : la barre reste à Tentacle, la page prend les couleurs du film.</Txt>
      <Segmented options={FILMS} value={film} onChange={setFilm} label="Quand un film est à l’écran" />
    </Gutter>
  );
}

function Mixer({ name, ...slider }: { name: string; value: number; min?: number; max: number; track?: typeof HUES; onChange: (value: number) => void }) {
  return <View style={st.half}><Txt kind="note" tone="ink3">{name}</Txt><Slider label={name} step={1} min={0} {...slider} /></View>;
}

/** Une vignette de thème montre SES couleurs, pas celles de la page : des couleurs fixes, prises dans la peau. */
function Tile({ face, width, on, onPress }: { face: SkinFace; width: number; on: boolean; onPress: () => void }) {
  const { dark } = face;
  return (
    <Press role="radio" state={{ checked: on }} label={NAMES[face.id]} onPress={onPress} style={{ width }}>
      <View style={[st.tile, { backgroundColor: dark.bg2 }]}>
        <View style={[st.dash, { backgroundColor: dark.key }]} />
        <View style={[st.rule, { backgroundColor: dark.fill2 }]} />
        <View style={[st.rule, { backgroundColor: dark.fill2 }]} />
        {on ? <Ring radius={14} gap={3} /> : null}
      </View>
      <Txt kind="chip" center lines={1} style={st.name}>{NAMES[face.id]}</Txt>
    </Press>
  );
}

const st = StyleSheet.create({
  lead: { marginTop: 10, marginBottom: 18 },
  panel: { marginTop: 18 },
  pair: { flexDirection: "row", gap: 18, marginBottom: 8 },
  half: { flex: 1 },
  code: { flexDirection: "row", alignItems: "center", justifyContent: "space-between", gap: 10 },
  tag: { paddingVertical: 8, paddingHorizontal: 12, flexShrink: 1 },
  film: { marginTop: 30 },
  explain: { marginTop: 6, marginBottom: 14 },
  tile: { height: 74, borderRadius: 14, padding: 10, justifyContent: "flex-end", gap: 4 },
  dash: { height: 11, width: "70%", borderRadius: 6 },
  rule: { height: 4, borderRadius: 2 },
  name: { marginTop: 8, marginBottom: 6 },
});

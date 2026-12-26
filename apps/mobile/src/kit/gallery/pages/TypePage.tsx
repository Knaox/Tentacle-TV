import { StyleSheet, View } from "react-native";

import { Caption, GiantTitle, Gutter, Icon, TYPE, Title, Txt, type IconName, type TextKind } from "../..";
import { GLYPHS } from "../../icons/glyphs.generated";

const ICONS = Object.keys(GLYPHS) as IconName[];

export function TypePage() {
  return (
    <Gutter>
      <GiantTitle size="film">Sueurs froides</GiantTitle>
      <GiantTitle size="film" style={st.gap}>À l’École du Çà !</GiantTitle>
      <GiantTitle size="page" style={st.gap}>Sur cet appareil</GiantTitle>
      <Title size="card" style={st.gap}>Le large ne répond plus</Title>
      <Title size="section" style={st.gap}>Combien de temps avez-vous ?</Title>
      <Title size="item" style={st.gap}>La Mort aux trousses</Title>
      <Caption>Le texte</Caption>
      {(Object.keys(TYPE) as TextKind[]).map((kind) => <Txt key={kind} kind={kind} style={st.line}>{`${kind} : une rupture vieille de quarante ans, 1 h 40`}</Txt>)}
      <Txt>Un émoji dans un texte : 🎬 🐙</Txt>
      <Title size="item">Et dans un titre : 🎬 🐙</Title>
      <Caption>Les encres</Caption>
      <Txt>L’encre du texte</Txt><Txt tone="ink2">L’encre seconde</Txt><Txt tone="ink3">La précision</Txt><Txt tone="key">La couleur vive</Txt><Txt tone="ok">Réussi</Txt><Txt tone="warn">Attention</Txt><Txt tone="bad">Erreur</Txt>
      <Caption>{`Les icônes : ${ICONS.length}`}</Caption>
      <View style={st.icons}>{ICONS.map((name) => <Icon key={name} name={name} size={24} tone="ink2" />)}</View>
    </Gutter>
  );
}

const st = StyleSheet.create({
  gap: { marginTop: 20 },
  line: { marginBottom: 8 },
  icons: { flexDirection: "row", flexWrap: "wrap", gap: 14 },
});

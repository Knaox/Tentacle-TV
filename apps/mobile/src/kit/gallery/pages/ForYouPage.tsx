import { useState } from "react";
import { StyleSheet, View } from "react-native";

import { Button, FilmTitle, GiantTitle, Gutter, Panel, PosterCard, Rail, RoundButton, Scene, Section, Shore, Slider, Txt, useKitSize, useSceneHeight } from "../..";
import { FILMS, RESUMABLE } from "../demo";

const hours = (minutes: number) => `${Math.floor(minutes / 60)} h ${String(minutes % 60).padStart(2, "0")}`;

export function ForYouPage() {
  const { pad } = useKitSize();
  const height = useSceneHeight("page");
  const [time, setTime] = useState(100);
  const film = RESUMABLE[3];
  return (
    <>
      <Scene picture={film.backdrop as never} focus={film.focus} height={height}>
        <Txt kind="strong" tone="key">94 % pour vous</Txt>
        <FilmTitle title={film.title} max={pad ? 150 : 118} style={st.title} />
        <Txt tone="ink2" style={st.why}>{`Parce que vous avez aimé Tears of Steel. ${pad ? film.story : ""}`.trim()}</Txt>
        <View style={st.actions}>
          <Button kind="action" icon="play-fill">Lire</Button>
          <Button kind="glass">Voir la fiche</Button>
          <RoundButton kind="glass" icon="prohibit-regular" label="Ne plus me proposer" />
        </View>
      </Scene>
      <Shore />
      <Gutter>
        <Section title="Combien de temps avez-vous ?" style={st.first}>
          <Panel loose style={st.time}>
            <View style={st.timeHead}>
              <GiantTitle size="page" max={46} lines={1}>{time >= 230 ? "Tout" : hours(time)}</GiantTitle>
              <View><Txt kind="note" tone="ink3" style={st.right}>Fini à 2 h 55</Txt><Txt kind="note" tone="ink3" style={st.right} num>{`${Math.round(time / 7)} titres possibles`}</Txt></View>
            </View>
            <Slider label="Temps disponible" spoken={hours(time)} value={time} min={5} max={230} step={5} onChange={setTime} />
          </Panel>
          <View style={st.gap} />
          <Rail items={FILMS} keyOf={(one) => one.id} render={(one) => <PosterCard bare width={86} title={one.title} picture={one.poster as never} />} />
        </Section>
      </Gutter>
    </>
  );
}

const st = StyleSheet.create({
  title: { marginTop: 4, marginBottom: 10 },
  why: { marginBottom: 16, maxWidth: 560 },
  actions: { flexDirection: "row", gap: 10 },
  first: { marginTop: 14 },
  time: { paddingVertical: 14, paddingHorizontal: 18 },
  timeHead: { flexDirection: "row", alignItems: "flex-end", justifyContent: "space-between" },
  right: { textAlign: "right" },
  gap: { height: 14 },
});

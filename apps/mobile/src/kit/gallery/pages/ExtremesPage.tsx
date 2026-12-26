import { useState } from "react";
import { StyleSheet, View } from "react-native";

import {
  Button, Caption, Chips, ColorRibbon, CountBadge, Face, Field, FilmTitle, GiantTitle, Grid, Gutter, Message, Meta, NamedAction, ActionRow, Notice, Panel, PosterCard, Progress, Rail, ResumeCard, RoundButton,
  Row, Section, Segmented, Star, SwitchRow, Tag, Title, WideCard,
} from "../..";
import { FILMS } from "../demo";

const LONG = "Docteur Folamour ou : comment j’ai appris à ne plus m’en faire et à aimer la bombe";
const SOLID = "Donaudampfschifffahrtselektrizitätenhauptbetriebswerkbauunterbeamtengesellschaft";
const ASIA = "千と千尋の神隠し";
const SEGMENTS = [{ key: "a", label: "Automatique selon la connexion" }, { key: "b", label: "Jamais" }, { key: "c", label: "Toujours, même en déplacement" }] as const;

/** Le pire de chaque pièce : ce qui déborde, ce qui manque, ce qui ne se coupe pas. */
export function ExtremesPage() {
  const [segment, setSegment] = useState<(typeof SEGMENTS)[number]["key"]>("a");
  const [text, setText] = useState("");
  return (
    <Gutter>
      <Caption>Titres</Caption>
      <FilmTitle title={LONG} />
      <GiantTitle size="film" style={st.gap}>{SOLID}</GiantTitle>
      <GiantTitle size="film" style={st.gap}>{ASIA}</GiantTitle>
      <GiantTitle size="film" style={st.gap}>Ô</GiantTitle>
      <GiantTitle size="page" style={st.gap}>{`🎬 ${LONG}`}</GiantTitle>
      <FilmTitle title="Un logo qui ne vient pas" logo="https://127.0.0.1:9/rien.png" style={st.gap} />
      <Title size="section" style={st.gap}>{SOLID}</Title>
      <Meta strong="Reste 11 h 59 min" items={["1964", "12 h 34 min", "Comédie, Guerre, Satire, Science-fiction, Thriller, Politique", null, undefined, ""]} style={st.gap}><Star value="10" /></Meta>
      <Caption>Boutons</Caption>
      <Button kind="action" icon="play-fill" wide>{`Reprendre ${LONG}`}</Button>
      <View style={[st.row, st.gap]}><Button icon="monitor_play-regular" style={st.grow}>Bande-annonce originale</Button><Button icon="users_three-regular" style={st.grow}>Regarder ensemble</Button></View>
      <View style={st.gap}><ActionRow>{["Ma liste", "Marquer comme vu", "Garder hors ligne", "Donaudampfschiff"].map((name) => <NamedAction key={name} name={name}><RoundButton size={54} icon="star-regular" label={name} /></NamedAction>)}</ActionRow></View>
      <Segmented style={st.gap} options={SEGMENTS} value={segment} onChange={setSegment} />
      <View style={st.gap}><Chips options={[{ key: "x", label: LONG }, { key: "y", label: "OK" }]} value="x" onChange={() => {}} /></View>
      <Section title="Des cartes sans rien">
        <Rail items={[1, 2, 3, 4]} keyOf={String} render={(i) => <PosterCard title={[LONG, SOLID, ASIA, "X"][i - 1]} note={i === 2 ? undefined : LONG} rating={i === 1 ? "10" : undefined} seen={i !== 3} progress={i === 4 ? 7 : undefined} picture={i === 3 ? "https://127.0.0.1:9/rien.jpg" : null} />} />
      </Section>
      <View style={st.gap}><Rail items={[1, 2, 3]} keyOf={String} render={(i) => i === 3 ? <WideCard title={SOLID} note={LONG} /> : <ResumeCard title={i === 1 ? LONG : ASIA} note="Reste 11 h 59 min" progress={i === 1 ? -1 : Number.NaN} current={i === 1} />} /></View>
      <Section title={LONG} more="Tout voir" note={LONG}><Rail items={[]} keyOf={String} render={() => <View />} /></Section>
      <Grid items={FILMS.slice(0, 2)} keyOf={(film) => film.id} render={(film, cell) => <PosterCard bare width={cell} title={film.title} picture={film.poster as never} rating={film.rating} />} />
      <Caption>Lignes</Caption>
      <Panel>
        <Row title={LONG} note={LONG} value={LONG} icon="info-regular" right={<CountBadge count={12345} />} onPress={() => {}} />
        <Row title={SOLID} note={SOLID} value="1" onPress={() => {}} />
        <SwitchRow title={LONG} note={SOLID} on onChange={() => {}} />
        <Row title="X" left={<Face name="" />} right={<Tag>{LONG}</Tag>} />
        <Row title="" />
      </Panel>
      <Caption>Le reste</Caption>
      <Field label={LONG} value={text} onChange={setText} placeholder={LONG} error={`Ce nom est déjà pris. ${LONG}`} />
      <View style={st.gap}><Progress value={3} /></View>
      <ColorRibbon colors={[]} style={st.gap} />
      <ColorRibbon colors={["#ff0000"]} height={24} style={st.gap} />
      <View style={st.gap}><Notice text={`${LONG}. ${LONG}`} /></View>
      <Message style={st.gap} title={SOLID} text={SOLID} />
    </Gutter>
  );
}

const st = StyleSheet.create({
  gap: { marginTop: 18 },
  row: { flexDirection: "row", gap: 10 },
  grow: { flex: 1 },
});

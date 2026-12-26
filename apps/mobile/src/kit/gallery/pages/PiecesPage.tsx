import { useState } from "react";
import { StyleSheet, View } from "react-native";

import {
  ActionRow, Button, Caption, Chip, Chips, CountBadge, Dot, Face, Gutter, Icon, Meta, NamedAction, Notice, Panel, Progress, RateStars, RoundButton, Row, Segmented, Slider, SplitProgress, Star,
  Switch, SwitchRow, Tag, ToggleButton, Txt, type ButtonKind,
} from "../..";
import { FACE } from "../demo";

const KINDS: { kind: ButtonKind; name: string }[] = [
  { kind: "action", name: "Principal" }, { kind: "plain", name: "Courant" }, { kind: "glass", name: "Verre" }, { kind: "quiet", name: "Discret" }, { kind: "white", name: "Lecteur" },
];
const TWO = [{ key: "a", label: "Pour vous" }, { key: "b", label: "Affiner" }] as const;
const FOUR = [{ key: "1", label: "4K" }, { key: "2", label: "1080p" }, { key: "3", label: "720p" }, { key: "4", label: "Auto" }] as const;

export function PiecesPage() {
  const [on, setOn] = useState({ list: true, fav: false, seen: true, power: true });
  const [two, setTwo] = useState<"a" | "b">("a");
  const [four, setFour] = useState<(typeof FOUR)[number]["key"]>("2");
  const [rate, setRate] = useState(3);
  const [level, setLevel] = useState(40);
  return (
    <Gutter>
      <Caption>Boutons</Caption>
      <View style={st.wrap}>{KINDS.map(({ kind, name }) => <Button key={kind} kind={kind} icon="play-fill">{name}</Button>)}</View>
      <View style={[st.wrap, st.gap]}>{KINDS.map(({ kind, name }) => <Button key={kind} kind={kind} size="small">{name}</Button>)}</View>
      <Button kind="action" size="big" wide icon="play-fill" style={st.gap}>Reprendre à 3:18</Button>
      <View style={[st.wrap, st.gap]}>
        <Button kind="action" busy>En cours</Button>
        <Button busy>En cours</Button>
      </View>
      <Caption>Éteints, puis les mêmes allumés</Caption>
      <View style={st.wrap}>{KINDS.map(({ kind, name }) => <Button key={kind} kind={kind} icon="play-fill" disabled>{name}</Button>)}</View>
      <Button kind="action" size="big" wide disabled={!on.power} style={st.gap}>Se connecter</Button>
      <View style={[st.wrap, st.gap]}>{KINDS.map(({ kind, name }) => <RoundButton key={kind} kind={kind} icon="trash-regular" label={name} disabled />)}<ToggleButton icon="heart" label="Favori" on disabled onChange={() => {}} /></View>
      <Panel style={st.gap}>
        <Row title="Réservé à l’administrateur" note="Demandez-lui de l’ouvrir" value="Non" icon="lock-regular" disabled />
        <SwitchRow title="Épisode suivant" note="Coupé par votre administrateur" on disabled onChange={() => {}} />
        <SwitchRow title="Épisode suivant" note="Le même, allumé" on={on.power} onChange={(power) => setOn({ ...on, power })} />
      </Panel>
      <Slider label="Volume" value={40} max={100} disabled />
      <RateStars value={3} onRate={() => {}} label="Votre note" disabled />
      <Caption>Boutons ronds et bascules</Caption>
      <View style={st.wrap}>
        {KINDS.map(({ kind, name }) => <RoundButton key={kind} kind={kind} icon="dots_three-bold" label={name} />)}
        <RoundButton size={42} icon="bell-regular" label="Notifications" dot />
        <RoundButton size={36} icon="magnifying_glass-regular" label="Rechercher" />
        <RoundButton icon="arrow_clockwise-bold" label="Réessayer" busy />
      </View>
      <View style={st.gap}>
        <ActionRow>
          <NamedAction name="Ma liste"><ToggleButton size={54} icon="bookmark_simple" label="Ma liste" on={on.list} onChange={(list) => setOn({ ...on, list })} /></NamedAction>
          <NamedAction name="Favoris"><ToggleButton size={54} icon="heart" label="Favoris" on={on.fav} onChange={(fav) => setOn({ ...on, fav })} /></NamedAction>
          <NamedAction name="Vu"><ToggleButton size={54} icon="check_circle" label="Vu" on={on.seen} onChange={(seen) => setOn({ ...on, seen })} /></NamedAction>
          <NamedAction name="Hors ligne"><RoundButton size={54} icon="arrow_line_down-regular" label="Garder hors ligne" /></NamedAction>
        </ActionRow>
      </View>
      <Caption>Puces, segments, interrupteur</Caption>
      <Chips options={[...TWO, ...FOUR.map((one) => ({ ...one, key: `f${one.key}` }))] as { key: string; label: string }[]} value={two} onChange={(key) => key.length === 1 && setTwo(key as "a" | "b")} />
      <View style={[st.wrap, st.gap]}><Chip icon="palette-fill" on>Couleur</Chip><Chip icon="clock-regular">Durée</Chip></View>
      <Segmented style={st.gap} options={TWO} value={two} onChange={setTwo} label="Page" />
      <Segmented style={st.gap} options={FOUR} value={four} onChange={setFour} label="Qualité" />
      <View style={[st.wrap, st.gap, st.middle]}>
        <Switch label="Allumé" on={on.power} onChange={(power) => setOn({ ...on, power })} />
        <Switch label="Éteint" on={!on.power} onChange={(power) => setOn({ ...on, power: !power })} />
        <Switch label="Bloqué" on disabled onChange={() => {}} />
      </View>
      <Caption>Curseur, avancement, note</Caption>
      <Slider label="Volume" value={level} max={100} step={1} spoken={`${level} %`} onChange={setLevel} />
      <View style={st.stack}>
        <Progress value={level / 100} label="Transfert" />
        <SplitProgress values={[1, 1, 0.52]} />
      </View>
      <RateStars value={rate} onRate={setRate} label="Votre note" spoken={`${rate} étoiles sur 5`} />
      <Caption>Étiquettes, visages, précisions</Caption>
      <View style={[st.wrap, st.middle]}>
        <Tag>Compte</Tag><Tag tone="key">Nouveau</Tag><Tag tone="ok" icon="check-bold">Prêt</Tag><Tag tone="warn">En attente</Tag><Tag tone="bad">Refusé</Tag>
        <CountBadge count={3} /><CountBadge count={128} /><Dot />
      </View>
      <View style={[st.wrap, st.gap, st.middle]}>
        <Face picture={FACE} name="Nora" size={56} selected />
        <Face picture={FACE} name="Nora" size={40} />
        <Face name="Émile" size={56} />
        <Face picture={FACE} name="Nora" size={56} radius={16} />
        <Icon name="heart-fill" tone="key" /><Icon name="film_strip-regular" size={28} /><Icon name="warning-regular" tone="bad" />
      </View>
      <Meta strong="Reste 5 min" items={["2012", null, "12 min", "Science-fiction, Action"]} style={st.gap}><Star value="7,6" /></Meta>
      <Caption>Panneau, avis</Caption>
      <Panel loose><Txt tone="ink2">Un panneau libre porte un texte, un curseur, un graphique. Sa couleur est un cran au-dessus de la page.</Txt></Panel>
      <View style={st.gap}><Notice text="Ajouté à votre liste" /></View>
      <View style={st.gap}><Notice icon="warning-regular" text="Le serveur n’a pas répondu. Votre note est gardée, elle partira toute seule." /></View>
    </Gutter>
  );
}

const st = StyleSheet.create({
  wrap: { flexDirection: "row", flexWrap: "wrap", gap: 10 },
  middle: { alignItems: "center" },
  gap: { marginTop: 14 },
  stack: { gap: 14, marginVertical: 12 },
});

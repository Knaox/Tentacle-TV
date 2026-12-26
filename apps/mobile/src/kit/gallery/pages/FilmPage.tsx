import { useState } from "react";
import { StyleSheet, View } from "react-native";

import {
  ActionRow, Button, ButtonRow, ColorRibbon, FilmTitle, Gutter, Lines, Meta, NamedAction, PersonCard, PosterCard, Rail, RateStars, RoundButton, Row, Scene, Section, Star, ToggleButton, Txt,
  useKitSize, useSceneHeight,
} from "../..";
import { FACE, FILMS, RESUMABLE } from "../demo";
import { DEMO_RIBBON } from "../demoRibbon";
import { HARD } from "../hard";
import { PassageBelow, PassageScene } from "../passages/Passage";
import { FilmArt } from "./FilmArt";
import type { PageProps } from "./index";

export function FilmPage({ film: hard, passage, skin }: PageProps) {
  const { pad } = useKitSize();
  const height = useSceneHeight("film");
  const [on, setOn] = useState({ list: false, fav: true, seen: false });
  const [rate, setRate] = useState(4);
  const film = HARD.find((one) => one.id === hard) ?? RESUMABLE[1];
  const toggles = (kind: "plain" | "glass", size: number) => [
    <ToggleButton key="list" kind={kind} size={size} icon="bookmark_simple" label="Ma liste" on={on.list} onChange={(list) => setOn({ ...on, list })} />,
    <ToggleButton key="fav" kind={kind} size={size} icon="heart" label="Favoris" on={on.fav} onChange={(fav) => setOn({ ...on, fav })} />,
    <ToggleButton key="seen" kind={kind} size={size} icon="check_circle" label="Vu" on={on.seen} onChange={(seen) => setOn({ ...on, seen })} />,
    <RoundButton key="keep" kind={kind} size={size} icon="arrow_line_down-regular" label="Garder hors ligne" />,
  ];
  return (
    <>
      <PassageScene kind={passage}>
      <Scene picture={film.backdrop} art={film.backdrop ? undefined : <FilmArt poster={film.poster} />} focus={film.focus} height={height} bottom={10}>
        <FilmTitle title={film.title} max={pad ? 116 : 104} lines={pad ? 1 : 2} width={pad ? 760 : undefined} />
        <Meta items={[film.year, film.length, film.genres]} style={st.meta}><Star value={film.rating} /></Meta>
        {pad ? <Txt kind="lead" tone="ink2" lines={3} style={st.story}>{film.story}</Txt> : null}
        {pad ? (
          <View style={st.padActions}>
            <Button kind="action" icon="play-fill">Reprendre à 3:18</Button>
            <Button kind="glass" icon="monitor_play-regular">Bande-annonce</Button>
            <Button kind="glass" icon="users_three-regular">Ensemble</Button>
            {toggles("glass", 50)}
          </View>
        ) : null}
      </Scene>
      </PassageScene>
      <PassageBelow kind={passage} skin={hard ?? skin}>
      <Gutter style={st.body}>
        {pad ? null : (
          <>
            <Button kind="action" size="big" wide icon="play-fill">Reprendre à 3:18</Button>
            <View style={st.four}>
              <ActionRow>{toggles("plain", 54).map((button, i) => <NamedAction key={i} name={["Ma liste", "Favoris", "Vu", "Hors ligne"][i]}>{button}</NamedAction>)}</ActionRow>
            </View>
            <Txt kind="lead" tone="ink2">{film.story}</Txt>
            <ButtonRow style={st.pair}>
              <Button icon="monitor_play-regular">Bande-annonce</Button>
              <Button icon="users_three-regular">Ensemble</Button>
            </ButtonRow>
          </>
        )}
        <Section title="Le film en couleurs" note="Du premier plan au générique. Touchez pour y aller.">
          <ColorRibbon colors={DEMO_RIBBON} height={pad ? 78 : 64} radius={14} label="Le film en couleurs" />
        </Section>
        <Section title="Votre note"><RateStars value={rate} onRate={setRate} label="Votre note" spoken={`${rate} étoiles sur 5`} /></Section>
        <Section title="Informations">
          <Lines>
            <Row title="Réalisation" value="Ian Hubert" />
            <Row title="Musique" value="Joram Letwory" />
            <Row title="Image" value="4K, HDR, Atmos" />
          </Lines>
        </Section>
        <Section title="Distribution">
          <Rail items={["Derek de Lint", "Sergio Hasselbaink", "Rogier Schippers", "Vanja Rukavina", "Denise Rebergen"]} keyOf={(name) => name} render={(name, i) => <PersonCard name={name} note={["Vieux Thom", "Barley", "Capitaine", "Jeune Thom", "Celia"][i]} picture={i === 0 ? FACE : null} />} />
        </Section>
        <Section title="Pour prolonger" more="Tout voir">
          <Rail items={FILMS} keyOf={(one) => one.id} render={(one) => <PosterCard title={one.title} note={one.year} rating={one.rating} seen={one.seen} picture={one.poster} />} />
        </Section>
      </Gutter>
      </PassageBelow>
    </>
  );
}

const st = StyleSheet.create({
  meta: { marginTop: 12 },
  story: { maxWidth: 560, marginTop: 12 },
  padActions: { flexDirection: "row", flexWrap: "wrap", gap: 8, marginTop: 20 },
  body: { paddingTop: 16 },
  four: { marginTop: 18, marginBottom: 20 },
  pair: { marginTop: 18 },
});

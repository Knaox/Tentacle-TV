import { StyleSheet, View } from "react-native";
import { useLocalSearchParams, useRouter } from "expo-router";
import { Button, FilmTitle, Gutter, Meta, PageBelow, PosterCard, Rail, RoundButton, Scene, Section, Txt, useSceneHeight } from "../..";
import { FILMS } from "../../gallery/demo";
import { Origin, ScreenScroll, useScreenBack } from "../../navigation";
import { openTitle } from "./BenchHome";

/** Une fiche factice, au poids d'une vraie : une scène, des textes, deux rangées. */
export function BenchTitle() {
  const { id } = useLocalSearchParams<{ id: string }>();
  const film = FILMS.find((one) => one.id === id) ?? FILMS[0];
  const height = useSceneHeight("film");
  const router = useRouter();
  const { back } = useScreenBack();
  return (
    <>
      <ScreenScroll>
        <Scene picture={(film.backdrop ?? film.poster) as never} focus={film.focus} height={height} bottom={10}>
          <FilmTitle title={film.title} max={104} lines={2} />
          <Meta items={[film.year, film.length, film.genres]} />
        </Scene>
        <PageBelow>
        <Gutter style={st.body}>
          <Button kind="action" size="big" wide icon="play-fill">Reprendre</Button>
          <Txt kind="lead" tone="ink2" style={st.story}>{film.story}</Txt>
          {["Pour prolonger", "De la même équipe"].map((title) => (
            <Section key={title} title={title}>
              <Rail
                items={FILMS.filter((one) => one.id !== film.id)} keyOf={(one) => one.id}
                render={(one) => (
                  <Origin id={`media:${one.id}`} image={one.poster} radius={12}>
                    <PosterCard title={one.title} note={one.year} picture={one.poster as never} bare onPress={() => router.push(openTitle(one.id))} />
                  </Origin>
                )}
              />
            </Section>
          ))}
        </Gutter>
        </PageBelow>
      </ScreenScroll>
      <View style={st.back}><RoundButton icon="arrow_left-bold" label="Retour" kind="glass" size={40} onPress={back} /></View>
    </>
  );
}

const st = StyleSheet.create({ body: { paddingTop: 16 }, story: { marginTop: 18 }, back: { position: "absolute", left: 16, top: 62 } });

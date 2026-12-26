import { useCallback, useRef, useState } from "react";
import { StyleSheet, View, type FlatList } from "react-native";
import { useSharedValue } from "react-native-reanimated";

import {
  Button, DarkSkin, FilmTitle, Gutter, Meta, Pips, PosterCard, Rail, ResumeCard, Scene, ScenePager, Section, Shore, Star, Title, ToggleButton, Txt, WideCard,
  useGutters, useKitSize, useSceneHeight,
} from "../..";
import { FILMS, RESUMABLE, RESUME_FACES, type DemoFilm } from "../demo";

/** L'accueil de la maquette, assemblé : la scène qu'on glisse et « Là où vous en étiez » ne font qu'un. */
export function HomePage() {
  const { pad, wide, width } = useKitSize();
  const { left, right } = useGutters();
  const height = useSceneHeight("hero");
  const [page, setPage] = useState(0);
  const [seen, setSeen] = useState<Record<string, boolean>>({});
  const place = useSharedValue(0);
  const shelf = useRef<FlatList<DemoFilm>>(null);
  const turn = useCallback((index: number) => {
    setPage(index);
    shelf.current?.scrollToIndex({ index, viewOffset: left });
  }, [left]);
  const card = pad ? (wide ? (width - left - right - 64) / 5 : 188) : 152;
  return (
    <>
      <View>
        <ScenePager
          items={RESUMABLE} faces={RESUME_FACES} keyOf={(film) => film.id} page={page} onPage={turn} place={place} height={height}
          render={(film, artStyle) => (
            <Scene picture={film.backdrop as never} focus={film.focus} height={height} artStyle={artStyle} bottom={pad ? 256 : 198}>
              <FilmTitle title={film.title} max={pad ? 128 : 104} width={pad ? 640 : undefined} />
              <Meta strong={film.left} items={[film.genres]} style={st.meta}><Star value={film.rating} /></Meta>
              {pad ? <Txt kind="lead" tone="ink2" lines={2} style={st.story}>{film.story}</Txt> : null}
              <View style={st.actions}>
                <Button kind="action" icon="play-fill" label={`Reprendre ${film.title}`}>Reprendre</Button>
                <Button kind="glass">Voir la fiche</Button>
                {pad ? <ToggleButton kind="glass" icon="bookmark_simple" label="Ma liste" on={false} onChange={() => {}} /> : null}
                {pad ? <ToggleButton kind="glass" icon="heart" label="Favori" on={false} onChange={() => {}} /> : null}
                <ToggleButton kind="glass" icon="check_circle" label="Vu" on={!!seen[film.id]} onChange={(on) => setSeen((was) => ({ ...was, [film.id]: on }))} />
              </View>
            </Scene>
          )}
        />
        <DarkSkin>
          <Gutter style={[st.shelf, { bottom: pad ? 20 : 10 }]}>
            <View style={st.shelfHead}>
              <Title size="item" style={st.grow}>Là où vous en étiez</Title>
              <Pips count={RESUMABLE.length} place={place} />
            </View>
            <Rail
              listRef={shelf} items={RESUMABLE} keyOf={(film) => film.id} itemWidth={card} gap={pad ? 16 : 12}
              render={(film, index) => (
                <ResumeCard title={film.title} note={film.left} spoken={`Reprendre ${film.title}`} picture={film.backdrop as never} focus={film.focus} progress={film.progress ?? 0} current={index === page} width={card} onPress={() => {}} onLongPress={() => {}} />
              )}
            />
          </Gutter>
        </DarkSkin>
      </View>
      <Shore />
      <Gutter>
        <Section title="Prochains épisodes" style={st.first}>
          <Rail items={RESUMABLE.slice(1, 4)} keyOf={(film) => film.id} render={(film) => <WideCard title={film.title} note={film.genres} picture={film.backdrop as never} focus={film.focus} progress={film.progress} />} />
        </Section>
        <Section title="Pour vous" more="Tout voir" onMore={() => {}}>
          <Rail items={FILMS} keyOf={(film) => film.id} render={(film) => <PosterCard title={film.title} note={film.year} rating={film.rating} seen={film.seen} picture={film.poster as never} />} />
        </Section>
      </Gutter>
    </>
  );
}

const st = StyleSheet.create({
  meta: { marginTop: 12, marginBottom: 16 },
  story: { maxWidth: 560, marginBottom: 18 },
  actions: { flexDirection: "row", gap: 10 },
  shelf: { position: "absolute", left: 0, right: 0 },
  shelfHead: { flexDirection: "row", alignItems: "center", marginBottom: 11 },
  grow: { flex: 1 },
  first: { marginTop: 14 },
});

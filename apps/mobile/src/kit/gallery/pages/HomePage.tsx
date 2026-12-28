import { useCallback, useMemo, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useSharedValue } from "react-native-reanimated";

import {
  Button, FilmTitle, Gutter, Meta, PosterCard, Rail, ResumeShelf, RoundButton, Scene, ScenePager, Section, Star, ToggleButton, Txt, WideCard, useKitSize, useResumeShelf, useSceneHeight,
} from "../..";
import { FILMS, RESUMABLE, faceOf } from "../demo";
import { HARD, hardFace } from "../hard";
import { PassageBelow, PassageScene } from "../passages/Passage";
import { FilmArt } from "./FilmArt";
import type { PageProps } from "./index";

const itemsOf = (films: typeof RESUMABLE) => films.map((film) => ({ ...film, key: film.id, left: film.left!, picture: film.backdrop ?? film.poster, progress: film.progress!, spoken: `Reprendre ${film.title}` }));
const nothing = () => {};

/** L'accueil de la maquette, assemblé : la scène qu'on glisse et « Là où vous en étiez » ne font qu'un. */
export function HomePage({ film: hard, passage, skin }: PageProps) {
  const films = useMemo(() => [...HARD.filter((one) => one.id === hard), ...RESUMABLE], [hard]);
  const faces = useMemo(() => films.map((film) => hardFace(film.id) ?? faceOf(film.id)), [films]);
  const items = useMemo(() => itemsOf(films), [films]);
  const { pad } = useKitSize();
  const height = useSceneHeight("hero");
  const { room } = useResumeShelf();
  const [page, setPage] = useState(0);
  const [seen, setSeen] = useState<Record<string, boolean>>({});
  const place = useSharedValue(0);
  const mark = useCallback((id: string, on: boolean) => setSeen((was) => ({ ...was, [id]: on })), []);
  return (
    <>
      <PassageScene kind={passage}>
      <View>
        <ScenePager
          items={films} faces={faces} keyOf={(film) => film.id} page={page} onPage={setPage} place={place} height={height}
          render={(film, artStyle) => (
            <Scene origin={`media:${film.id}`} picture={film.backdrop} art={film.backdrop ? undefined : <FilmArt poster={film.poster} />} focus={film.focus} height={height} artStyle={artStyle} bottom={room} lift={pad ? 0 : 72}>
              <FilmTitle title={film.title} max={pad ? 128 : 76} width={pad ? 640 : undefined} />
              <Meta strong={film.left} items={[film.genres]} style={st.meta}><Star value={film.rating} /></Meta>
              {pad ? <Txt kind="lead" tone="ink2" lines={2} style={st.story}>{film.story}</Txt> : null}
              <View style={st.actions}>
                <Button kind="action" size={pad ? "normal" : "big"} style={!pad && st.grow} icon="play-fill" label={`Reprendre ${film.title}`}>Reprendre</Button>
                {pad ? <Button kind="glass">Voir la fiche</Button> : <RoundButton kind="glass" size={56} icon="info-regular" label="Voir la fiche" />}
                {pad ? <ToggleButton kind="glass" icon="bookmark_simple" label="Ma liste" on={false} onChange={nothing} /> : null}
                {pad ? <ToggleButton kind="glass" icon="heart" label="Favori" on={false} onChange={nothing} /> : null}
                <ToggleButton kind="glass" size={pad ? 50 : 56} icon="check_circle" label="Vu" on={!!seen[film.id]} onChange={(on) => mark(film.id, on)} />
              </View>
            </Scene>
          )}
        />
        <ResumeShelf title="Là où vous en étiez" items={items} current={page} place={place} onPress={(item) => setPage(items.indexOf(item))} onPlay={nothing} onLongPress={nothing} holdLabel="Plus de gestes" />
      </View>
      </PassageScene>
      <PassageBelow kind={passage} skin={hard ?? skin}>
      <Gutter>
        <Section title="Prochains épisodes" style={st.first}>
          <Rail items={RESUMABLE.slice(1, 4)} keyOf={(film) => film.id} render={(film) => <WideCard title={film.title} note={film.genres} picture={film.backdrop} focus={film.focus} progress={film.progress} />} />
        </Section>
        <Section title="Pour vous" more="Tout voir" onMore={nothing}>
          <Rail items={FILMS} keyOf={(film) => film.id} render={(film) => <PosterCard origin={`media:${film.id}`} title={film.title} note={film.year} rating={film.rating} seen={film.seen} picture={film.poster} />} />
        </Section>
      </Gutter>
      </PassageBelow>
    </>
  );
}

const st = StyleSheet.create({
  meta: { marginTop: 12, marginBottom: 16 },
  story: { maxWidth: 560, marginBottom: 18 },
  actions: { flexDirection: "row", gap: 10 },
  first: { marginTop: 14 },
  grow: { flex: 1 },
});

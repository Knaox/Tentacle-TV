import { useCallback, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useSharedValue } from "react-native-reanimated";

import {
  Button, FilmTitle, Gutter, Meta, PosterCard, RESUME_SHELF, Rail, ResumeShelf, Scene, ScenePager, Section, Shore, Star, ToggleButton, Txt, WideCard, useKitSize, useSceneHeight,
} from "../..";
import { FILMS, RESUMABLE, RESUME_FACES } from "../demo";

const ITEMS = RESUMABLE.map((film) => ({ ...film, key: film.id, left: film.left!, picture: film.backdrop, progress: film.progress!, spoken: `Reprendre ${film.title}` }));
const nothing = () => {};

/** L'accueil de la maquette, assemblé : la scène qu'on glisse et « Là où vous en étiez » ne font qu'un. */
export function HomePage() {
  const { pad } = useKitSize();
  const height = useSceneHeight("hero");
  const [page, setPage] = useState(0);
  const [seen, setSeen] = useState<Record<string, boolean>>({});
  const place = useSharedValue(0);
  const mark = useCallback((id: string, on: boolean) => setSeen((was) => ({ ...was, [id]: on })), []);
  return (
    <>
      <View>
        <ScenePager
          items={RESUMABLE} faces={RESUME_FACES} keyOf={(film) => film.id} page={page} onPage={setPage} place={place} height={height}
          render={(film, artStyle) => (
            <Scene origin={`media:${film.id}`} picture={film.backdrop} focus={film.focus} height={height} artStyle={artStyle} bottom={pad ? RESUME_SHELF.pad : RESUME_SHELF.phone}>
              <FilmTitle title={film.title} max={pad ? 128 : 104} width={pad ? 640 : undefined} />
              <Meta strong={film.left} items={[film.genres]} style={st.meta}><Star value={film.rating} /></Meta>
              {pad ? <Txt kind="lead" tone="ink2" lines={2} style={st.story}>{film.story}</Txt> : null}
              <View style={st.actions}>
                <Button kind="action" icon="play-fill" label={`Reprendre ${film.title}`}>Reprendre</Button>
                <Button kind="glass">Voir la fiche</Button>
                {pad ? <ToggleButton kind="glass" icon="bookmark_simple" label="Ma liste" on={false} onChange={nothing} /> : null}
                {pad ? <ToggleButton kind="glass" icon="heart" label="Favori" on={false} onChange={nothing} /> : null}
                <ToggleButton kind="glass" icon="check_circle" label="Vu" on={!!seen[film.id]} onChange={(on) => mark(film.id, on)} />
              </View>
            </Scene>
          )}
        />
        <ResumeShelf title="Là où vous en étiez" items={ITEMS} current={page} place={place} onPress={nothing} onLongPress={nothing} holdLabel="Plus de gestes" />
      </View>
      <Shore before="text" />
      <Gutter>
        <Section title="Prochains épisodes" style={st.first}>
          <Rail items={RESUMABLE.slice(1, 4)} keyOf={(film) => film.id} render={(film) => <WideCard title={film.title} note={film.genres} picture={film.backdrop} focus={film.focus} progress={film.progress} />} />
        </Section>
        <Section title="Pour vous" more="Tout voir" onMore={nothing}>
          <Rail items={FILMS} keyOf={(film) => film.id} render={(film) => <PosterCard origin={`media:${film.id}`} title={film.title} note={film.year} rating={film.rating} seen={film.seen} picture={film.poster} />} />
        </Section>
      </Gutter>
    </>
  );
}

const st = StyleSheet.create({
  meta: { marginTop: 12, marginBottom: 16 },
  story: { maxWidth: 560, marginBottom: 18 },
  actions: { flexDirection: "row", gap: 10 },
  first: { marginTop: 14 },
});

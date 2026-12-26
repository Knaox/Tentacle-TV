import { useMemo, useState } from "react";
import { StyleSheet, View } from "react-native";
import { Gesture } from "react-native-gesture-handler";
import { runOnJS, useAnimatedStyle, useSharedValue, withSpring, withTiming } from "react-native-reanimated";

import { Button, Chips, ColorRibbon, GiantTitle, Gutter, Lines, OrderRow, Picture, RoundButton, SwipeRow, Title, Txt, useKitSize } from "../..";
import { FILMS, type DemoFilm } from "../demo";
import { DEMO_RIBBON } from "../demoRibbon";

const FILTERS = [{ key: "all", label: "Tout" }, { key: "new", label: "Pas commencés" }, { key: "on", label: "En cours" }, { key: "done", label: "Terminés" }] as const;

export function ListPage() {
  const [filter, setFilter] = useState<(typeof FILTERS)[number]["key"]>("all");
  const [films, setFilms] = useState(FILMS.slice(0, 6));
  const [sorting, setSorting] = useState(false);
  return (
    <Gutter>
      <GiantTitle size="page">Ma liste</GiantTitle>
      <Txt tone="ink2" num style={st.count}>7 titres, 8 h 57</Txt>
      <View style={st.actions}>
        <Button kind="action" icon="play-fill">Lancer la soirée</Button>
        <RoundButton icon="share_network-regular" label="Partager la liste" />
        <RoundButton icon="funnel-regular" label="Trier" />
        <RoundButton icon="dots_six_vertical-regular" label="Ranger" onPress={() => setSorting((was) => !was)} />
      </View>
      <View style={st.filters}><Chips options={FILTERS} value={filter} onChange={setFilter} label="Montrer" /></View>
      <Lines>
        {films.map((film, i) => sorting
          ? <Handled key={film.id} film={film} lifted={i === 1} />
          : <Swiped key={film.id} film={film} onRemove={() => setFilms((was) => was.filter((one) => one.id !== film.id))} />)}
      </Lines>
    </Gutter>
  );
}

function FilmLine({ film }: { film: DemoFilm }) {
  const { pad } = useKitSize();
  return (
    <View style={st.line}>
      <Picture source={film.poster as never} name={film.title} radius={9} style={{ width: pad ? 66 : 58 }} />
      <View style={st.grow}>
        <Title size="item" lines={2}>{film.title}</Title>
        <Txt kind="note" tone="ink3" lines={1} style={st.note}>{`${film.year}, ${film.length}, ${film.genres}`}</Txt>
        {pad ? <ColorRibbon colors={DEMO_RIBBON} height={10} style={st.ribbon} /> : null}
      </View>
      <RoundButton size={44} icon="play-fill" label={`Lire ${film.title}`} />
    </View>
  );
}

/** Le geste de `kit/motion` (`useSwipeRow`), réduit à ce que la galerie doit montrer. */
function Swiped({ film, onRemove }: { film: DemoFilm; onRemove: () => void }) {
  const x = useSharedValue(0);
  const gesture = useMemo(() => Gesture.Pan().activeOffsetX([-12, 12]).failOffsetY([-10, 10])
    .onUpdate((event) => { x.value = event.translationX; })
    .onEnd((event) => {
      if (event.translationX + event.velocityX * 0.15 < -170) x.value = withTiming(-500, { duration: 200 }, () => runOnJS(onRemove)());
      else x.value = withSpring(0, { damping: 26, stiffness: 300 });
    }), [x, onRemove]);
  const style = useAnimatedStyle(() => ({ transform: [{ translateX: x.value }] }));
  const leftStyle = useAnimatedStyle(() => ({ opacity: x.value > 0 ? 1 : 0 }));
  const rightStyle = useAnimatedStyle(() => ({ opacity: x.value < 0 ? 1 : 0 }));
  return <SwipeRow swipe={{ gesture, style, leftStyle, rightStyle }}><FilmLine film={film} /></SwipeRow>;
}

function Handled({ film, lifted }: { film: DemoFilm; lifted: boolean }) {
  const gesture = useMemo(() => Gesture.Pan(), []);
  return <OrderRow drag={{ gesture, style: null }} lifted={lifted} handleLabel={`Déplacer ${film.title}`}><FilmLine film={film} /></OrderRow>;
}

const st = StyleSheet.create({
  count: { marginTop: 10 },
  actions: { flexDirection: "row", gap: 10, marginTop: 18 },
  filters: { marginTop: 18, marginBottom: 12 },
  line: { flexDirection: "row", alignItems: "center", gap: 15, paddingVertical: 9 },
  grow: { flex: 1 },
  note: { marginTop: 4 },
  ribbon: { marginTop: 10 },
});

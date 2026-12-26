import { useState } from "react";
import { StyleSheet, View } from "react-native";

import { Button, Chips, ColorRibbon, GiantTitle, Gutter, Lines, OrderRow, Picture, RoundButton, SwipeRow, Title, Txt, useKitSize } from "../..";
import { useDragOrder, useDragOrderRow, useSwipeRow, type DragOrder } from "../../motion";
import { FILMS, type DemoFilm } from "../demo";
import { DEMO_RIBBON } from "../demoRibbon";

const FILTERS = [{ key: "all", label: "Tout" }, { key: "new", label: "Pas commencés" }, { key: "on", label: "En cours" }, { key: "done", label: "Terminés" }] as const;

export function ListPage() {
  const [filter, setFilter] = useState<(typeof FILTERS)[number]["key"]>("all");
  const [films, setFilms] = useState(FILMS.slice(0, 6));
  const [sorting, setSorting] = useState(false);
  const { pad } = useKitSize();
  const order = useDragOrder({
    count: films.length, rowHeight: pad ? 118 : 106,
    onMove: (from, to) => setFilms((was) => {
      const next = [...was];
      next.splice(to, 0, ...next.splice(from, 1));
      return next;
    }),
  });
  return (
    <Gutter>
      <GiantTitle size="page">Ma liste</GiantTitle>
      <Txt tone="ink2" num style={st.count}>7 titres, 8 h 57</Txt>
      <View style={st.actions}>
        <Button kind="action" icon="play-fill">Lancer la soirée</Button>
        <RoundButton icon="share_network-regular" label="Partager la liste" />
        <RoundButton icon="funnel-regular" label="Ranger" onPress={() => setSorting((was) => !was)} />
      </View>
      <View style={st.filters}><Chips options={FILTERS} value={filter} onChange={setFilter} label="Montrer" /></View>
      {sorting
        ? <View>{films.map((film, i) => <Handled key={film.id} film={film} order={order} index={i} />)}</View>
        : <Lines>{films.map((film) => <Swiped key={film.id} film={film} onRemove={() => setFilms((was) => was.filter((one) => one.id !== film.id))} />)}</Lines>}
    </Gutter>
  );
}

function FilmLine({ film }: { film: DemoFilm }) {
  const { pad } = useKitSize();
  return (
    <View style={st.line}>
      <Picture source={film.poster} name={film.title} radius={9} style={{ width: pad ? 66 : 58 }} />
      <View style={st.grow}>
        <Title size="section" lines={2}>{film.title}</Title>
        <Txt kind="note" tone="ink3" lines={1} style={st.note}>{`${film.year}, ${film.length}, ${film.genres}`}</Txt>
        {pad ? <ColorRibbon colors={DEMO_RIBBON} height={10} style={st.ribbon} /> : null}
      </View>
      <RoundButton size={44} icon="play-fill" label={`Lire ${film.title}`} />
    </View>
  );
}

function Swiped({ film, onRemove }: { film: DemoFilm; onRemove: () => void }) {
  const swipe = useSwipeRow({ onLeft: onRemove, removesLeft: true, onRight: () => {} });
  return <SwipeRow swipe={swipe}><FilmLine film={film} /></SwipeRow>;
}

function Handled({ film, order, index }: { film: DemoFilm; order: DragOrder; index: number }) {
  const drag = useDragOrderRow(order, index);
  return (
    <OrderRow drag={drag} lifted={order.lifted === index} handleLabel={`Déplacer ${film.title}`}>
      <View style={{ height: order.rowHeight, justifyContent: "center" }}><FilmLine film={film} /></View>
    </OrderRow>
  );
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

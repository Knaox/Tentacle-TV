/** Le banc des mouvements : un accueil factice, ses rangées d'affiches, et un bouton par mouvement. */
import { useCallback } from "react";
import { StyleSheet, View } from "react-native";
import { useRouter, type Href } from "expo-router";
import { Button, Gutter, GiantTitle, PosterCard, Rail, Section } from "../..";
import { FILMS, type DemoFilm } from "../../gallery/demo";
import { Origin, ScreenScroll } from "../../navigation";
import { toast } from "../toastStore";
import { BenchSheets } from "./BenchSheets";

export const openTitle = (id: string) => `/dev/motion-title?id=${id}` as Href;

export function BenchHome() {
  const router = useRouter();
  const poster = useCallback((film: DemoFilm) => (
    <Origin id={`media:${film.id}`} image={film.poster} radius={12}>
      <PosterCard title={film.title} picture={film.poster as never} bare onPress={() => router.push(openTitle(film.id))} />
    </Origin>
  ), [router]);
  return (
    <ScreenScroll belowHeader>
      <Gutter>
        <GiantTitle size="page">Mouvements</GiantTitle>
        <View style={st.row}>
          <Button onPress={() => router.push("/dev/motion-page" as Href)}>Glisser</Button>
          <Button onPress={() => router.push("/dev/motion-rise" as Href)}>Monter</Button>
          <Button onPress={() => toast({ text: "Ajouté à Ma liste", icon: "bookmark_simple-fill" })}>Avis</Button>
        </View>
        <BenchSheets />
        {SHELVES.map((title, shelf) => (
          <Section key={title} title={title}>
            <Rail items={[...FILMS.slice(shelf), ...FILMS.slice(0, shelf)]} keyOf={(film) => film.id} render={poster} />
          </Section>
        ))}
      </Gutter>
    </ScreenScroll>
  );
}

const SHELVES = ["Pour vous", "Récemment ajoutés", "Animations", "Courts métrages", "À revoir", "Au hasard"];
const st = StyleSheet.create({ row: { flexDirection: "row", gap: 10, marginTop: 14 } });

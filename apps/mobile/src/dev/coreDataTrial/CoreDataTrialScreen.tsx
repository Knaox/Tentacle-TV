/**
 * L'écran d'essai des crochets du moteur : une vraie séance, de vraies rangées, une fiche et ses gestes. Il ne
 * ressemble à rien de l'app : il montre ce que chaque crochet rend, et combien de fois le moteur a été interrogé.
 *
 *   xcrun simctl openurl <appareil> "tentacle://dev/core-data"
 */
import { useEffect, useState } from "react";
import { Pressable, ScrollView, StyleSheet, Text, View } from "react-native";
import {
  CoreFeature, CoreScreenActive, startCoreSession, useCoreEvent, useCoreGesture, useCorePages, useCoreQuery, useCoreSession,
  useWhenTexts, useClockTexts, type CoreQuery,
} from "@tentacle-tv/api-client";
import type { CardModel } from "@tentacle-tv/core/generated/CardModel";

const IMAGES = { posterHeight: 300, bannerHeight: 0, logoHeight: 0 };
const row = (name: "resume" | "nextUp" | "watched" | "favorites") => ({ domain: "library", type: "homeRowCards", row: name, imageSizes: IMAGES }) as const;

const said = (query: CoreQuery<unknown>): string => `${query.status}${query.refreshing ? " · relit" : ""}${query.code ? ` · ${query.code}` : ""}`;

function Row({ name, onOpen }: { name: "resume" | "nextUp" | "watched" | "favorites"; onOpen: (id: string) => void }) {
  const cards = useCoreQuery(row(name));
  return (
    <View style={styles.block}>
      <Text style={styles.title}>{name} : {said(cards)}</Text>
      {cards.data?.slice(0, 4).map((card: CardModel) => (
        <Pressable key={card.key} accessibilityRole="button" accessibilityLabel={`ouvrir ${card.item.Id}`} onPress={() => onOpen(card.item.Id)}>
          <Text style={styles.line}>{card.key} {Math.round(card.progressPercent)} %</Text>
        </Pressable>
      ))}
    </View>
  );
}

function Fiche({ itemId }: { itemId: string }) {
  const intent = { domain: "library", type: "ficheView", itemId } as const;
  const fiche = useCoreQuery(intent);
  const gesture = (toggle: "favorite" | "played") => ({
    ask: (on: boolean) => ({ domain: "library", type: "setUserData", toggle, itemId, on }) as const,
    show: (on: boolean, cache: Parameters<NonNullable<Parameters<typeof useCoreGesture>[0]["show"]>>[1]) =>
      cache.patch(intent, (view) => ({ ...view, userData: { ...view.userData, [toggle === "favorite" ? "favorite" : "played"]: on } })),
  });
  const favorite = useCoreGesture(gesture("favorite"));
  const played = useCoreGesture(gesture("played"));
  const [clock] = useClockTexts([(fiche.data?.runtimeMinutes ?? 0) * 60]);
  if (!fiche.data) return <Text style={styles.title}>fiche : {said(fiche)}</Text>;
  const state = fiche.data.userData as unknown as Record<string, unknown>;
  return (
    <View style={styles.block}>
      <Text style={styles.title}>{fiche.data.name} ({clock}) : {said(fiche)}</Text>
      <Text style={styles.line}>{JSON.stringify(state)}</Text>
      <Button label={`favori ${favorite.pending ? "…" : ""}`} onPress={() => void favorite.run(!state.favorite)} />
      <Button label={`vu ${played.pending ? "…" : ""}`} onPress={() => void played.run(!state.played)} />
      <Text style={styles.line}>refus : {favorite.code ?? played.code ?? "aucun"}</Text>
    </View>
  );
}

function Button({ label, onPress }: { label: string; onPress: () => void }) {
  return (
    <Pressable accessibilityRole="button" accessibilityLabel={label} style={styles.button} onPress={onPress}>
      <Text style={styles.line}>{label}</Text>
    </Pressable>
  );
}

function Found() {
  const pages = useCorePages((limit: number) => ({ domain: "library", type: "searchView", query: "the", limit }) as const, { first: 5, next: () => null });
  return <Text style={styles.line}>recherche « the » : {pages.status}, {pages.pages.length} page</Text>;
}

export function CoreDataTrialScreen() {
  const session = useCoreSession();
  const [opened, setOpened] = useState<string | null>(null);
  const [covered, setCovered] = useState(false);
  const [events, setEvents] = useState<string[]>([]);
  const [now] = useWhenTexts([{ atMs: 1_798_243_200_000, style: "moment" }]);
  useEffect(() => void startCoreSession(), []);
  useCoreEvent("freshness", "stale", (event) =>
    setEvents((known) => [`périmé : ${event.about.join(", ") || "—"} ; titres ${event.titles ? event.titles.length : "non"}`, ...known].slice(0, 6)),
  );
  return (
    <ScrollView style={styles.page} contentContainerStyle={styles.content}>
      <Text style={styles.title}>{session ? `${session.userName} · ${session.mode}` : "pas de séance"} · {now}</Text>
      <CoreFeature is="community.stats"><Text style={styles.line}>statistiques : ici</Text></CoreFeature>
      <Found />
      <Button label={covered ? "découvrir l'accueil" : "recouvrir l'accueil"} onPress={() => setCovered((on) => !on)} />
      {events.map((event, index) => <Text key={index} style={styles.line}>{event}</Text>)}
      {opened ? <Fiche itemId={opened} /> : null}
      <CoreScreenActive active={!covered}>
        <Row name="resume" onOpen={setOpened} />
        <Row name="nextUp" onOpen={setOpened} />
        <Row name="favorites" onOpen={setOpened} />
        <Row name="watched" onOpen={setOpened} />
      </CoreScreenActive>
    </ScrollView>
  );
}

const styles = StyleSheet.create({
  page: { flex: 1, backgroundColor: "#180a2c" },
  content: { padding: 20, paddingTop: 70, gap: 10 },
  block: { gap: 4 },
  title: { color: "#f7f5fe", fontSize: 15, fontWeight: "600" },
  line: { color: "#d3cee0", fontSize: 13 },
  button: { minHeight: 44, justifyContent: "center", paddingHorizontal: 12, borderRadius: 10, backgroundColor: "#2d1f46" },
});

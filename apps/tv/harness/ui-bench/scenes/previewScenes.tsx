import { useEffect, useState } from "react";
import { StyleSheet, Text, View } from "react-native";
import { CARD_SIZE_GRID_COLUMNS, CARD_SIZES, previewZoneShown, type CardSize } from "@tentacle-tv/tv-core";
import { CardSizeProvider } from "../../../src/redesign/cards/cardSizeMode";
import {
  TrailerPreviewProvider, usePreviewZoneCard, usePreviewZoneState, usePreviewZoneStore, type PreviewZoneRenderer,
} from "../../../src/redesign/cards/trailerPreviewPort";
import { PreviewZoneView } from "../../../src/redesign/previewZone/PreviewZoneView";
import { zoneModelOfCard, zoneModelOfHero } from "../../../src/redesign/previewZone/zoneModel";
import { PosterGrid } from "../../../src/redesign/screens/library/PosterGrid";
import { cardOf, yearOf } from "../data/models";
import type { BenchScene } from "./types";

/**
 * La ZONE D'APERÇU des grilles (Parcourir), sans serveur : la zone de la page montre la carte
 * focalisée (fond, logo, titre, légende) et, `PREVIEW_DELAY_MS` après le
 * focus, une fausse vidéo OPAQUE (`FAKE_VIDEO`) qui entre en fondu sur le fond,
 * avec l'indice Lecture/Pause. Ce qu'on juge : la zone toujours au même
 * endroit, quelle que soit la colonne ; le texte lisible sur le dégradé ; la
 * rangée ou la ligne focalisée juste sous la zone ; rien de la zone ne
 * recouvre une carte ; la carte ne grandit jamais.
 */

const FAKE_VIDEO = (
  <View style={StyleSheet.absoluteFill}>
    <View style={[StyleSheet.absoluteFill, { backgroundColor: "#c2185b" }]} />
    <Text style={{ position: "absolute", top: 24, right: 32, color: "white", fontSize: 32, fontWeight: "700" }}>APERÇU</Text>
  </View>
);

/** Comme dans l'app, la vidéo paraît APRÈS le focus (le délai de l'utilisateur, plus court ici). */
const PREVIEW_DELAY_MS = 600;
const PLAYING = { paused: false, muted: false };

/** La zone du banc : la règle et la vue de l'app, une fausse vidéo à la place du lecteur. */
export const BenchZone: PreviewZoneRenderer = ({ hero = null, fallback = null }) => {
  const store = usePreviewZoneStore();
  if (!store) return null;
  return <BenchZoneBody hero={hero} fallback={fallback} store={store} />;
};

function BenchZoneBody({ hero, fallback, store }: { hero: Parameters<typeof zoneModelOfHero>[0] | null; fallback: Parameters<typeof zoneModelOfCard>[0] | null; store: NonNullable<ReturnType<typeof usePreviewZoneStore>> }) {
  const state = usePreviewZoneState(store);
  const last = usePreviewZoneCard(store);
  const shown = previewZoneShown(state, { hasHero: hero !== null, fallbackId: fallback?.id ?? null });
  const card = shown?.kind === "card" ? (last?.id === shown.id ? last : fallback) : null;
  const model = shown?.kind === "hero" && hero ? zoneModelOfHero(hero) : card ? zoneModelOfCard(card, null) : null;
  const [playing, setPlaying] = useState(false);
  useEffect(() => {
    setPlaying(false);
    if (!state.focused) return undefined;
    const timer = setTimeout(() => setPlaying(true), PREVIEW_DELAY_MS);
    return () => clearTimeout(timer);
  }, [state.focused, state.since]);
  return <PreviewZoneView model={model} heroRoom={shown?.kind === "hero"} video={FAKE_VIDEO} videoShown={playing} remote={playing ? PLAYING : null} />;
}

const LABELS: Readonly<Record<CardSize, string>> = { small: "Petite", normal: "Normale", large: "Grande" };
function wrap(size: CardSize, child: React.ReactElement) {
  return (
    <CardSizeProvider size={size}>
      <TrailerPreviewProvider zone={BenchZone}>{child}</TrailerPreviewProvider>
    </CardSizeProvider>
  );
}

/** Première, deuxième, avant-dernière et dernière colonnes de la deuxième ligne, puis la première de la troisième. */
const gridFocusKeys = (columns: number) => [1, 2, columns - 1, columns].map((column) => `grid:${columns + column - 1}`).concat(`grid:${2 * columns}`);

export const PREVIEW_SCENES: BenchScene[] = CARD_SIZES.flatMap((size): BenchScene[] => [
  {
    id: `apercu/grille-${size}`,
    group: "Zone d'aperçu",
    label: `Grille (Films), la zone quelle que soit la colonne · ${LABELS[size]}`,
    focusKeys: gridFocusKeys(CARD_SIZE_GRID_COLUMNS[size]),
    settleMs: 2400,
    render: (data) => wrap(size, <PosterGrid cards={data.list("movies", 48).map((item) => ({ ...cardOf(data, item, yearOf(item)), trailer: { kind: "item" as const, itemId: item.Id } }))} />),
  },
]);

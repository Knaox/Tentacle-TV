/**
 * Octave mobile — une AMBIANCE : sa couleur (assombrie là où le nom se pose, la règle du bureau), son image si l'extension en donne une,
 * son nom. Toucher : sa page ; le bouton : sa playlist, d'un geste.
 */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { LinearGradient } from "expo-linear-gradient";
import { Image } from "expo-image";
import type { ExternalMusicMood } from "@tentacle-tv/shared/music";
import { Icon, Press, Title } from "@/kit";
import { useOctaveNav } from "../env/nav";
import { useArtworkAccess } from "../env/artworkAccess";
import { useMoodPlay } from "../env/useMoodPlay";
import { artworkSource } from "../ui/artworkSource";
import { artOf } from "../ui/rowArt";

export const MOOD_WIDTH = 190;

/** Ses encres, posées par le moteur sur chaque ambiance : du coin du nom à l'autre, et le voile de son image. */
interface Inked {
  inks: { dark: string; light: string; veil: string };
}

export const MoodCard = memo(function MoodCard({ mood, width }: { mood: ExternalMusicMood; width: number }) {
  const { t } = useTranslation("music");
  const nav = useOctaveNav();
  const play = useMoodPlay();
  const access = useArtworkAccess();
  const { inks } = mood as ExternalMusicMood & Inked;
  const picture = artworkSource(artOf(mood) ?? null, null, Number.POSITIVE_INFINITY, access, false);
  return (
    <Press label={t("moods.open", { name: mood.name })} onPress={() => nav.mood(mood.id)} style={{ width }}>
      <View style={st.card}>
        <LinearGradient colors={[inks.dark, inks.light]} start={FROM} end={TO} style={StyleSheet.absoluteFill} />
        {picture ? (
          <>
            <Image source={picture} style={StyleSheet.absoluteFill} contentFit="cover" transition={180} accessible={false} />
            <LinearGradient colors={[inks.veil, "rgba(0, 0, 0, 0.12)"]} start={FROM} end={TO} style={StyleSheet.absoluteFill} />
          </>
        ) : null}
        <Title size="item" lines={2} style={st.name}>{mood.name}</Title>
        <Press label={t("moods.play", { name: mood.name })} onPress={() => void play(mood.id)} scale={0.9} hitSlop={4} style={st.play}><Icon name="play-fill" size={15} color="#141018" /></Press>
      </View>
    </Press>
  );
});

const FROM = { x: 0, y: 0 };
const TO = { x: 1, y: 1 };

const st = StyleSheet.create({
  card: { height: 112, borderRadius: 20, overflow: "hidden", paddingHorizontal: 16, paddingVertical: 14, borderCurve: "continuous" },
  name: { maxWidth: "86%" },
  play: { position: "absolute", right: 12, bottom: 12, width: 38, height: 38, borderRadius: 19, alignItems: "center", justifyContent: "center", backgroundColor: "rgba(255, 255, 255, 0.94)" },
});

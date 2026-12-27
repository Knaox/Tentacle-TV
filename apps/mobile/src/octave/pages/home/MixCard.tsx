/**
 * Octave mobile — un MIX du jour : son nom en grand, aux couleurs de sa première pochette, trois pochettes en éventail. Toucher : sa page ;
 * le bouton l'écoute sans quitter l'accueil, et le met en pause ou le reprend quand c'est lui qui joue.
 */
import { memo, useMemo } from "react";
import { StyleSheet, View } from "react-native";
import Animated from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import type { MusicHomeMix } from "@tentacle-tv/shared/music";
import { mixContextId, mixMosaic, mixSubtitle, mixTitle } from "@tentacle-tv/shared/octave";
import { Press, RoundButton, SkinProvider, Title, Txt, useSkin } from "@/kit";
import { useOctaveNav } from "../env/nav";
import { usePagesContextId, usePagesPlayer, usePagesWantsPlay } from "../env/pagesPlayer";
import { playFrom } from "../env/playFrom";
import { Artwork } from "../ui/Artwork";
import { useCoverFace } from "../ui/useCoverFace";

export const MIX_WIDTH = { phone: 236, pad: 276 } as const;

export const MixCard = memo(function MixCard({ mix, width }: { mix: MusicHomeMix; width: number }) {
  const urls = useMemo(() => mixMosaic(mix.tracks), [mix.tracks]);
  const face = useCoverFace(`mix:${mix.id}`, urls[0]);
  return <SkinProvider face={face}><Card mix={mix} width={width} urls={urls} /></SkinProvider>;
});

function Card({ mix, width, urls }: { mix: MusicHomeMix; width: number; urls: readonly (string | null)[] }) {
  const { t, i18n } = useTranslation("music");
  const { styles } = useSkin();
  const nav = useOctaveNav();
  const player = usePagesPlayer();
  const contextId = mixContextId(mix);
  const current = usePagesContextId() === contextId;
  const playing = usePagesWantsPlay() && current;
  const title = mixTitle(mix);
  const name = title.key === "octaveHome.mixArtist" ? t(title.key, { artist: title.artist }) : t(title.key);
  const toggle = () => { if (current) player?.toggle(); else playFrom(player, mix.tracks, 0, contextId); };
  return (
    <Press label={t("octaveHome.mixOpen", { title: name })} onPress={() => nav.homeMix(mix.id)} scale={0.975} style={{ width }}>
      <Animated.View style={[st.card, styles.fill.bg3]}>
        <Title size="section" lines={2} style={st.name}>{name}</Title>
        <Txt kind="cardNote" tone="ink2" lines={1} style={st.note}>{mixSubtitle(mix, i18n.language)}</Txt>
        {urls.slice(0, 3).reverse().map((url, i, fan) => (
          <View key={i} style={[st.cover, FAN[i + (3 - fan.length)]]}><Artwork url={url} size={COVER} radius={14} /></View>
        ))}
        <RoundButton kind="action" size={46} icon={playing ? "pause-fill" : "play-fill"} label={t("octaveHome.mixPlay", { title: name })} onPress={toggle} style={st.play} />
      </Animated.View>
    </Press>
  );
}

const COVER = 108;
/** L'éventail de la maquette : celle de devant est la première du mix. */
const FAN = [
  { right: 68, bottom: -24, transform: [{ rotate: "-14deg" }] },
  { right: 38, bottom: -30, transform: [{ rotate: "-3deg" }] },
  { right: 8, bottom: -36, transform: [{ rotate: "8deg" }] },
];

const st = StyleSheet.create({
  card: { height: 204, borderRadius: 24, overflow: "hidden", padding: 18, borderCurve: "continuous" },
  name: { maxWidth: "92%" },
  note: { marginTop: 5 },
  cover: { position: "absolute" },
  play: { position: "absolute", left: 16, bottom: 16 },
});

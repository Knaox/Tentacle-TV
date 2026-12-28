/**
 * LA MUSIQUE EST DE L'APP (25/12) : montée une fois au-dessus des deux modes, elle pose le mini-lecteur dans la coquille et dit
 * au moteur ce que lui ne voit pas. Ce qui la met en pause et ce qui l'arrête, c'est lui qui le sait : passer d'Octave aux
 * films n'y touche pas, un film ouvert par lui la met en pause de lui-même, un autre compte l'arrête.
 */
import { useEffect, useRef } from "react";
import { usePathname } from "expo-router";
import { setShell, useShell } from "@/kit/shell/shellStore";
import { setKeptPlayHandler } from "../offline/keptPlayPort";
import { useOctaveMode } from "../mode/octaveModeStore";
import { OctavePagesHost } from "../pages/actions/OctavePagesHost";
import { WidgetHost } from "../widget/WidgetHost";
import { noteMusicPath } from "./goToMusicPage";
import { MiniPlayer } from "./MiniPlayer";
import { music, openMusic, tellMusic } from "./music";
import { useMusicHere } from "./useMusic";

/** Une vidéo qui n'est pas une séance du moteur : l'ancien lecteur (le nouveau le dit lui-même), une bande-annonce. */
const plays = (path: string): boolean => path.startsWith("/watch/") || path === "/trailer";

export function MusicHost() {
  const inOctave = useOctaveMode();
  const here = useMusicHere();
  // Octave est monté (par son commutateur, ou par un lien, sans que le mode ait changé) : ses feuilles sont déjà là.
  const mounted = useShell((s) => s.music !== null);
  const path = usePathname();
  const video = plays(path);
  noteMusicPath(path);

  // Au premier usage d'Octave, jamais avant : au repos, rien n'est ouvert.
  useEffect(() => { if (inOctave) void openMusic(); }, [inOctave]);
  const was = useRef(inOctave);
  useEffect(() => {
    if (was.current && !inOctave) void tellMusic("modeLeft");
    was.current = inOctave;
  }, [inOctave]);
  useEffect(() => { if (video) void tellMusic("video"); }, [video]);
  // « Sur cet appareil » lit un titre gardé depuis les deux modes.
  useEffect(() => {
    setKeptPlayHandler(music.playList);
    return () => setKeptPlayHandler(null);
  }, []);
  useEffect(() => { setShell({ mini: MiniPlayer, miniShown: here }); }, [here]);
  // Le choix d'une playlist et ses avis vivent dans la coquille d'Octave : ailleurs, la musique apporte les siens.
  return (
    <>
      {here && !mounted ? <OctavePagesHost /> : null}
      <WidgetHost inOctave={inOctave || mounted} />
    </>
  );
}

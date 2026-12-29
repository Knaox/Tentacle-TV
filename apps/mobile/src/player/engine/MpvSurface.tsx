import { useImperativeHandle, useRef } from "react";
import { Platform, StyleSheet, useWindowDimensions } from "react-native";
import { MpvPlayerView, type MpvPlayerViewHandle } from "../../../modules/mpv-player";
import { positionAbove } from "../subtitles/floor";
import { useGlide } from "../subtitles/useGlide";
import { useEngineSettings } from "./engineSettings";
import type { NativeSurfaceProps } from "./surface";

interface Props extends NativeSurfaceProps {
  /** Android : la fréquence que l'écran a prise pour ce film ; 0 : la sienne. */
  refreshRate: number;
}

/**
 * Le lecteur AVANCÉ (libmpv, iOS et Android) : une surface. Le moteur le mène en natif — ouvertures, pauses, sauts, pistes —
 * et l'écran n'y pose que ce qui dépend de lui : la place des sous-titres, que mpv dessine, au-dessus des commandes.
 */
export function MpvSurface({ ref, session, refreshRate, subtitleFloor, picture, onPictureInPicture, onAirPlay, onPicture }: Props) {
  const view = useRef<MpvPlayerViewHandle>(null);
  const { subtitleScale, subtitlePosition } = useEngineSettings();
  const place = useGlide(positionAbove(subtitleFloor, subtitlePosition, useWindowDimensions(), picture));

  useImperativeHandle(ref, () => ({
    // La vue est peut-être déjà partie : elle s'éteint alors d'elle-même.
    release: () => void view.current?.release().catch(() => undefined),
    enterPictureInPicture: () => void view.current?.startPictureInPicture(),
    debugSystem: async (step) => (await view.current?.debugSystem(step)) ?? "",
  }), []);

  return (
    <MpvPlayerView
      ref={view}
      style={StyleSheet.absoluteFill}
      session={session}
      subtitleScale={subtitleScale}
      subtitlePosition={place}
      frameRate={Platform.OS === "android" ? refreshRate : undefined}
      onPicture={({ nativeEvent: { width, height } }) => onPicture(width, height)}
      onAirPlayRoute={({ nativeEvent }) => onAirPlay(nativeEvent.active)}
      onPipChanged={({ nativeEvent }) => onPictureInPicture(nativeEvent.active)}
    />
  );
}

// Dérivé de Streamyfin — https://github.com/streamyfin/streamyfin
// (modules/mpv-player/src/MpvPlayer.types.ts, révision 4faddc5f du 2026-09-12),
// publié sous Mozilla Public License 2.0. Ce fichier reste couvert par la
// MPL-2.0 (https://mozilla.org/MPL/2.0/) ; adaptation Tentacle TV : la vue ne
// reçoit que sa séance, le moteur Tentacle mène mpv en natif.
import type { StyleProp, ViewStyle } from "react-native";

type NativeEvent<T> = (event: { nativeEvent: T }) => void;

/** Les props de la vue native (celles que `MpvPlayerModule.swift` et `.kt` déclarent) : rien de ce que mpv joue. */
export interface MpvPlayerNativeProps {
  /** La séance de lecture que ce lecteur joue (`openSession`) : il s'y présente lui-même, et n'en change plus. */
  session: number;
  /** Facteur d'échelle des sous-titres (1 = taille de la piste). */
  subtitleScale?: number;
  /** Position verticale en pourcentage de la hauteur (100 = bas de l'image). */
  subtitlePosition?: number;
  /**
   * Android seulement : la cadence du film, sur laquelle l'écran se cale
   * (0 = ne rien demander ; la fréquence d'origine revient). iOS l'ignore.
   */
  frameRate?: number;
  style?: StyleProp<ViewStyle>;
  /** La taille de l'image, dès qu'elle est connue. */
  onPicture?: NativeEvent<{ width: number; height: number }>;
  /** iOS : l'image dans l'image s'est ouverte ou refermée. */
  onPipChanged?: NativeEvent<{ active: boolean }>;
  /** iOS : le son part sur AirPlay, ou en revient. */
  onAirPlayRoute?: NativeEvent<{ active: boolean }>;
}

/** Les commandes impératives de la vue, exposées par la ref. */
export interface MpvPlayerViewHandle {
  /** iOS : ouvre l'image dans l'image. Android passe par l'activité (`player-pip`). */
  startPictureInPicture(): Promise<void>;
  /**
   * Quitter le lecteur : mpv, image dans l'image, écran verrouillé et session
   * audio s'éteignent pour de bon — à appeler AVANT de fermer l'écran, pendant
   * que la vue existe encore. La vue ne se relance plus.
   */
  release(): Promise<void>;
  /** iOS, développement seulement : `unplug`, `began`, `ended`, `resume`, `lock`, ou un geste (`play`, `pause`, `forward`…). */
  debugSystem(step: string): Promise<string>;
}

/** Le réglage « Moteur vidéo » : automatique, ou l'un des deux imposé. Le moteur le lit (`tentacle_video_engine`). */
export type VideoEngineSetting = "auto" | "native" | "mpv";

export type MobilePlatform = "ios" | "android";

/** Une position dite par le lecteur, en secondes du film. */
export interface EngineProgressData {
  currentTime: number;
  playableDuration: number;
}

/**
 * LE CONTRAT D'UN LECTEUR, tel qu'il se pose à l'écran : ce qu'il reçoit, ce qu'il raconte. Le lecteur du système, le
 * lecteur avancé et une télé sont trois adaptateurs du MÊME contrat ; l'écran ne sait pas lequel joue.
 */
import type { Ref } from "react";
import type { PlayerAudioPick } from "@tentacle-tv/core/generated/PlayerAudioPick";
import type { PlayerLoad } from "@tentacle-tv/core/generated/PlayerLoad";
import type { PlayerSubtitle } from "@tentacle-tv/core/generated/PlayerSubtitle";
import type { SoundFact } from "@tentacle-tv/core/generated/sound/SoundFact";
import type { FilmClock } from "../session/clock";
import type { Teller } from "../session/teller";

/**
 * Les ordres du moteur que l'écran relaie au lecteur en place. Ce qu'il ne sait pas faire, il l'ignore ; un lecteur tenu en
 * natif (mpv, une télé) les reçoit sans passer par ici.
 */
export interface SurfaceHandle {
  /** Au temps du LECTEUR, à l'image près. */
  seek?(seconds: number): void;
  audio?(pick: PlayerAudioPick): void;
  subtitle?(subtitle: PlayerSubtitle): void;
  /** Le flux s'est-il perdu sans erreur ? Il répond en le racontant (`streamChecked`). */
  checkStream?(): void;
  /**
   * La page est partie : moteur, image dans l'image, écran verrouillé et session audio s'éteignent, sans attendre que la vue
   * meure. Laissés à elle, ils survivaient parfois à l'écran.
   */
  release(): void;
  /** iOS : ouvrir l'image dans l'image de ce lecteur. Android passe par l'activité. */
  enterPictureInPicture(): void;
  /** Bancs de développement (iOS) : un geste ou une coupure du système, rejoués par leur chemin ; `lock` : ce que montre l'écran verrouillé. */
  debugSystem?(step: string): Promise<string>;
}

/** Un lecteur tenu en natif : sa séance suffit, il parle au moteur sans l'app. */
export interface NativeSurfaceProps extends Pick<SurfaceProps, "ref" | "subtitleFloor" | "picture" | "onPictureInPicture" | "onAirPlay" | "onPicture"> {
  session: number;
}

/** Un lecteur que l'app mène : celui du système. */
export interface SurfaceProps {
  ref?: Ref<SurfaceHandle>;
  /** L'ouverture à jouer. Une autre remplace celle-ci. */
  load: PlayerLoad;
  teller: Teller;
  /** L'heure du film, pour les sous-titres que l'app dessine. */
  clock: FilmClock;
  paused: boolean;
  /** Vitesse de lecture : le rattrapage doux de « Regarder ensemble » (0,95 à 1,05). */
  rate: number;
  /** Les commandes sont là : les sous-titres se tiennent au moins à tant de points du bas de l'écran. 0 : à leur place. */
  subtitleFloor: number;
  /** L'image, quand on la connaît. */
  picture: { width: number; height: number } | null;
  /** La lecture s'est arrêtée ou a repris d'elle-même : écran verrouillé, casque, appel. */
  onPausedByItself(paused: boolean): void;
  /** Ce que le système a fait au son (un appel, une autre app, un casque retiré) : le moteur décide si le film reprendra. */
  onSound(fact: SoundFact): void;
  /** Où en est la lecture, au temps du lecteur, pour la barre : la réserve comprise. */
  onProgress(positionSeconds: number, bufferedSeconds: number): void;
  onPictureInPicture(active: boolean): void;
  /** iOS : le son part sur AirPlay, ou en revient. */
  onAirPlay(active: boolean): void;
  /** La taille de l'image, dès qu'elle est connue : la petite fenêtre en prend la forme. */
  onPicture(width: number, height: number): void;
}

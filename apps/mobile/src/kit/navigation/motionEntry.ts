/**
 * L'état de mouvement d'un écran de la pile, tout en valeurs partagées : le ressort, le doigt et les
 * styles se lisent sur le fil d'interface, sans repasser par React.
 */
import { makeMutable, type SharedValue } from "react-native-reanimated";
import type { OriginImage } from "./originRegistry";
import { createDeparture, type Departure } from "./departure";
import { createSceneGate, type SceneGate } from "./sceneGate";
import type { MotionMode, Rect } from "./zoomGeometry";

export interface OriginMemory {
  uid: number;
  id: string | null;
  scope: string | null;
}

/** Ce que l'écran du DESSOUS lit de celui qui le couvre. À part : Reanimated fige tout objet qu'un worklet emporte. */
export interface Cover {
  p: SharedValue<number>;
  how: SharedValue<MotionMode>;
  settled: SharedValue<number>;
  /** Il s'en va : ce qu'il couvrait se touche déjà, sans attendre que React l'apprenne. */
  leaving: SharedValue<boolean>;
}

export interface MotionEntry {
  key: string;
  cover: Cover;
  /** 0 : à sa place d'origine. 1 : ouvert. */
  p: SharedValue<number>;
  driftX: SharedValue<number>;
  driftY: SharedValue<number>;
  /** 1 : posé, plus rien ne bouge ; l'écran du dessous ne se peint plus. */
  settled: SharedValue<number>;
  /** Le mouvement joué en ce moment : un fondu quand l'écran en remplace un autre. */
  how: SharedValue<MotionMode>;
  rect: SharedValue<Rect>;
  /** 1 : la page n'a pas encore son contenu ; l'image d'origine la couvre, où qu'en soit le mouvement. */
  hold: SharedValue<number>;
  /** 0 : l'image de départ n'est pas encore peinte, l'écran ne se montre pas et sa carte reste à sa place. */
  lit: SharedValue<number>;
  departure: Departure;
  /** Le haut de la page qui défile ; négatif tant qu'aucune ne s'est déclarée. */
  scrollTop: SharedValue<number>;
  /** Une zone garde le doigt pour elle (curseur, carte à lancer). */
  held: SharedValue<boolean>;
  mode: MotionMode;
  /** Il ne se montre pas (un lien profond qui rend la main) : jamais de mouvement, même en remplaçant. */
  still: boolean;
  /** Déjà ouvert à son premier rendu (lancement, lien profond) : rien à jouer. */
  opened: boolean;
  /** L'image qui grandit ; nulle en mouvement réduit, où la page fond telle quelle. */
  image: OriginImage | null;
  /** La même, floutée sous le décor tant qu'il n'est pas là : jamais un trou. Mouvement réduit compris. */
  standIn: OriginImage | null;
  /** L'écran s'ouvre sur un grand décor : ce qui dit quand lever l'image. */
  scene: SceneGate | null;
  radius: number;
  /** La forme de l'image de départ, hauteur sur largeur. */
  aspect: number;
  origin: OriginMemory | null;
  /** Le doigt l'a déjà refermé : l'état d'expo-router n'a plus qu'à suivre. */
  thrown: boolean;
  /** Son retour est fini avant que l'état ne le sache. */
  away: boolean;
}

/** Aucune page ne s'est déclarée : on ne tire pas vers le bas un écran dont on ignore le défilement. */
export const NO_SCROLL = -1e9;

const later = (run: () => void, ms: number) => {
  const timer = setTimeout(run, ms);
  return () => clearTimeout(timer);
};

export function createEntry(
  key: string,
  mode: MotionMode,
  rect: Rect,
  opened: boolean,
  still: boolean,
  source: { origin: OriginMemory | null; image: OriginImage | null; standIn: OriginImage | null; radius: number },
  hasScene: boolean,
): MotionEntry {
  const p = makeMutable(opened ? 1 : 0);
  const how = makeMutable<MotionMode>(mode);
  const settled = makeMutable(opened ? 1 : 0);
  const leaving = makeMutable(false);
  return {
    key,
    cover: { p, how, settled, leaving },
    p,
    driftX: makeMutable(0),
    driftY: makeMutable(0),
    settled,
    how,
    rect: makeMutable(rect),
    hold: makeMutable(!opened && source.image !== null ? 1 : 0),
    lit: makeMutable(opened || source.image === null ? 1 : 0),
    departure: createDeparture(later),
    scrollTop: makeMutable(NO_SCROLL),
    held: makeMutable(false),
    mode,
    opened,
    still,
    aspect: rect.h / rect.w,
    scene: hasScene && !opened ? createSceneGate(later) : null,
    thrown: false,
    away: false,
    ...source,
  };
}

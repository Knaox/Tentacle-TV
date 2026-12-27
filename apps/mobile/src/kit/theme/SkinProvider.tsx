import { createContext, useCallback, useContext, useEffect, useMemo, useRef, useState, useSyncExternalStore, type ReactNode } from "react";
import {
  Easing, ReduceMotion, runOnUI, useAnimatedReaction, useDerivedValue, useSharedValue, withTiming, type SharedValue,
} from "react-native-reanimated";

import { useTheme } from "@/theme/appThemeContext";
import { strongContrast, useStrongContrast } from "./contrast";
import { mixTrack, toCss } from "./mix";
import { useRestingFace, type RestingPlace } from "./restingFace";
import { NO_SCENE } from "./sceneEdge";
import { baseOf, pack, roleAt, type Role, type SkinFace, type SkinMode } from "./roles";
import { baseFor, useSkinStyles, type SkinBase, type SkinBases, type SkinSource, type SkinStyles } from "./skinStyles";

/**
 * D'une peau à l'autre : la durée et la courbe de la maquette. Un fondu de couleurs ne déplace rien : il reste en
 * mouvement réduit.
 */
const CHANGE = { duration: 550, easing: Easing.bezier(0.23, 1, 0.32, 1), reduceMotion: ReduceMotion.Never };

/** Du sombre au clair (le système bascule, un réglage) : assez long pour l'œil, trop court pour attendre. */
const TURN = { ...CHANGE, duration: 420, easing: Easing.inOut(Easing.quad) };

export interface Skin {
  mode: SkinMode;
  /** Le mode de la PAGE. Sur une image, `mode` est toujours `dark` : une scène demande ici où elle est posée. */
  page: SkinMode;
  /** À poser dans `style` d'un composant ANIMÉ (`Animated.View`, `Txt`, `Icon`) : la couleur suit la peau toute seule. */
  styles: SkinStyles;
  /**
   * Vêt une autre peau : 0,55 s, sur le fil d'interface. La même (`id`) : rien. `via` : les couleurs du chemin, quand il
   * va loin en teinte (`appearance.passage`) — en ligne droite, du violet au vert, il traverserait un gris.
   */
  wear: (face: SkinFace, via?: SkinFace[]) => void;
  /** La couleur d'arrivée d'un rôle, lue UNE fois : elle ne suit pas. Pour la prop d'une vue native, `useSettledColor`. */
  color: (role: Role) => string;
}

/** Ce qui conduit la peau d'un écran, une seule fois, quel que soit le mode lu. */
interface SkinDrive extends SkinSource {
  track: SharedValue<number[][]>;
  place: SharedValue<number>;
  wear: Skin["wear"];
  /** Côté JavaScript : les peaux en jeu, celle où l'on est ou va, et si une scène qu'on glisse les conduit. */
  live: { faces: SkinFace[]; at: number; followed: boolean };
  /** Prévient ceux qui lisent la couleur d'arrivée (`useSettledColor`). */
  arrivals: Set<() => void>;
}

interface SkinValue extends Skin {
  drive: SkinDrive;
  bases: SkinBases;
  /** Déjà sur une image : une scène dans une scène ne refait pas ses styles. */
  over: boolean;
  /** Où commence la page sous la scène, dans le contenu de l'écran (`PageBelow`) ; `NO_SCENE` sans image en haut. */
  edge: SharedValue<number>;
  /** Le système demande plus de contraste. */
  strong: boolean;
}

const SkinContext = createContext<SkinValue | null>(null);

function useDrive(face: SkinFace, strong: boolean): SkinDrive {
  const [live] = useState(() => ({ faces: [face], at: 0, followed: false }));
  const [arrivals] = useState(() => new Set<() => void>());
  const cache = useRef<{ face: SkinFace; strong: boolean; packed: number[] } | null>(null);
  const rest = useCallback(() => {
    const worn = live.faces[live.at];
    const more = strongContrast();
    if (cache.current?.face !== worn || cache.current.strong !== more) cache.current = { face: worn, strong: more, packed: pack(worn, more) };
    return cache.current.packed;
  }, [live]);
  const [first] = useState(() => [rest()]);
  const track = useSharedValue(first);
  const place = useSharedValue(0);
  const now = useDerivedValue(() => (_WORKLET ? mixTrack(track.value, place.value) : rest()));

  const wear = useCallback((next: SkinFace, via: SkinFace[] = []) => {
    if (live.faces[live.at].id === next.id) return;
    live.faces = [next];
    live.at = 0;
    arrivals.forEach((tell) => tell());
    const steps = [...via, next].map((one) => pack(one, strongContrast()));
    runOnUI(() => {
      "worklet";
      // Repart de la couleur AFFICHÉE : changer d'avis en route ne saute pas.
      track.value = [mixTrack(track.value, place.value), ...steps];
      place.value = 0;
      place.value = withTiming(steps.length, CHANGE);
    })();
  }, [live, arrivals, place, track]);

  // Le réglage du système change pendant que l'écran est là : les mêmes peaux, rangées autrement.
  const told = useRef(strong);
  useEffect(() => {
    if (told.current === strong) return;
    told.current = strong;
    arrivals.forEach((tell) => tell());
    const packed = live.faces.map((one) => pack(one, strong));
    const at = live.at;
    runOnUI(() => {
      "worklet";
      track.value = packed;
      place.value = at;
    })();
  }, [strong, live, arrivals, track, place]);

  const [drive] = useState(() => ({ now, rest, track, place, live, arrivals, wear }));
  return drive;
}

/**
 * Où lire la palette d'un mode ; en changer est un fondu, repris d'où il en est. `lead` : qui en décide sur le fil
 * d'interface, sans attendre un rendu.
 */
function useBase(mode: SkinMode, lead?: SharedValue<SkinMode>): SkinBase {
  const modeRef = useRef(mode);
  modeRef.current = mode;
  const value = useSharedValue(baseOf(mode));
  const was = useSharedValue(baseOf(mode));
  const turn = useSharedValue(1);
  const [dark, light] = [baseOf("dark"), baseOf("light")];
  const turnTo = useCallback((next: number) => {
    "worklet";
    if (value.value === next) return;
    // Changer d'avis en route : l'autre bout redevient le départ, au même point du chemin.
    const reached = turn.value < 1 ? 1 - turn.value : 0;
    was.value = value.value;
    value.value = next;
    turn.value = reached;
    turn.value = withTiming(1, TURN);
  }, [value, was, turn]);
  useEffect(() => { if (!lead) runOnUI(turnTo)(baseOf(mode)); }, [mode, lead, turnTo]);
  useAnimatedReaction(() => lead?.value ?? null, (next) => { if (next) turnTo(next === "dark" ? dark : light); }, [lead, turnTo, dark, light]);
  const [base] = useState<SkinBase>(() => ({ value, was, turn, rest: () => baseOf(modeRef.current) }));
  return base;
}

/** Les styles d'un mode, sur une peau déjà conduite. `page` : ce que lit le bas d'une scène. */
function useSkinValue(drive: SkinDrive, mode: SkinMode, own: SkinBase, page: SkinBase, pageMode: SkinMode): Omit<SkinValue, "over" | "edge" | "strong"> {
  const [bases] = useState<SkinBases>(() => ({ own, page }));
  const styles = useSkinStyles(drive, bases);
  return useMemo(() => ({
    mode, page: pageMode, styles, drive, bases,
    wear: drive.wear,
    color: (role) => toCss(drive.rest()[baseFor(bases, role).rest() + roleAt(role)]),
  }), [mode, pageMode, styles, drive, bases]);
}

interface SkinProviderProps {
  /** La peau de l'écran ; la changer, c'est la vêtir en fondu. Absente : le thème du profil, ou celle qu'on portait déjà. */
  face?: SkinFace;
  /** Sans peau à lui : ce que cet endroit porte au repos. La barre et la colonne disent `frame`. */
  place?: RestingPlace;
  /** `dark` : l'écran reste sombre en thème clair aussi (lecteur, « Qui regarde ? »). Absent : l'apparence de l'app. */
  mode?: SkinMode;
  /** Le même mode, décidé sur le fil d'interface (l'en-tête, quand la page passe dessous) : les couleurs n'attendent pas le rendu. */
  lead?: SharedValue<SkinMode>;
  children: ReactNode;
}

/** Un par écran. */
export function SkinProvider({ face, place = "page", mode, lead, children }: SkinProviderProps) {
  const theme = useTheme();
  const strong = useStrongContrast();
  const resting = useRestingFace(place);
  const drive = useDrive(face ?? resting, strong);
  // Un écran qui a porté un film ne le quitte pas pour le thème parce que sa réponse se relit.
  const dressed = useRef(face !== undefined);
  const edge = useSharedValue(NO_SCENE);
  const worn = mode ?? theme.scheme;
  const page = useBase(worn, lead);
  const own = useSkinValue(drive, worn, page, page, worn);
  const value = useMemo<SkinValue>(() => ({ ...own, over: false, edge, strong }), [own, edge, strong]);
  // Une scène qu'on glisse conduit la peau : l'écran ne la lui reprend pas, sinon les deux se mêlent.
  useEffect(() => {
    if (face) dressed.current = true;
    const next = face ?? (dressed.current ? undefined : resting);
    if (next && !drive.live.followed) drive.wear(next);
  }, [drive, face, resting]);
  return <SkinContext.Provider value={value}>{children}</SkinContext.Provider>;
}

function useSkinInside(): SkinValue {
  const skin = useContext(SkinContext);
  if (!skin) throw new Error("useSkin : cet écran n'a pas de <SkinProvider>.");
  return skin;
}

/**
 * La peau d'un écran, portée AILLEURS dans l'arbre : une feuille se dessine dans la coquille et garde les couleurs de
 * l'écran qui l'ouvre, fondus compris. L'écran la prête (`useSkinLoan`), `LentSkin` la pose ; il doit rester monté dessous.
 * Le TYPE posé ne change jamais tant que la feuille vit : React la jetterait en plein mouvement, et elle remonterait du bas.
 */
export type SkinLoan = SkinValue | null;
export function useSkinLoan(): SkinLoan {
  return useContext(SkinContext);
}
export function LentSkin({ loan, children }: { loan: SkinLoan; children: ReactNode }) {
  return loan ? <SkinContext.Provider value={loan}>{children}</SkinContext.Provider> : <SkinProvider>{children}</SkinProvider>;
}

export function useSkin(): Skin {
  return useSkinInside();
}

/** Où commence la page sous la scène : `PageBelow` l'écrit, l'heure du téléphone et l'en-tête le lisent (`statusInkAt`). */
export function usePageEdge(): SharedValue<number> {
  return useSkinInside().edge;
}

/**
 * La peau suit un DOIGT : la page 1,3 d'une scène qu'on glisse porte la deuxième peau, à 30 % de la troisième.
 * `place` vit sur le fil d'interface (un défilement) ; `settled` est la page posée, dite par React.
 */
export function useFollowSkin(faces: SkinFace[], place: SharedValue<number>, settled: number): void {
  // Un à un : `drive` entier dans un worklet y emporterait `live`, que React écrit, et Reanimated le figerait.
  const { strong, drive: { track, place: target, live, arrivals } } = useSkinInside();
  useEffect(() => {
    if (faces.length === 0) return undefined;
    live.followed = true;
    live.faces = faces;
    live.at = Math.min(Math.max(0, settled), faces.length - 1);
    const packed = faces.map((one) => pack(one, strong));
    runOnUI(() => {
      "worklet";
      track.value = packed;
    })();
    return () => { live.followed = false; };
  // La page posée se suit au rendu, juste dessous.
  // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [track, live, faces, strong]);
  // Pendant le rendu, pas dans un effet : ce qui se monte dans ce même rendu (le liseré de la carte choisie) prend sa
  // couleur d'arrivée ici, et rien ne viendrait plus la corriger une fois le doigt posé.
  if (faces.length > 0 && live.faces === faces) live.at = Math.min(Math.max(0, settled), faces.length - 1);
  useEffect(() => { arrivals.forEach((tell) => tell()); }, [arrivals, faces, settled]);
  useDerivedValue(() => {
    if (_WORKLET) target.value = place.value;
  });
}

/**
 * Ce qui vit SUR une image reste sombre, même en thème clair : une scène, une affiche plein cadre. La peau est celle de
 * l'écran, qui continue de la conduire. Un jeu de styles par appel, dans les deux modes : quand le système bascule, une
 * scène garde son arbre, donc son image à l'écran. En créer un en route la remontait, et elle clignotait. Jamais un par
 * carte d'une liste ; dans une autre, il ne coûte rien.
 */
export function DarkSkin({ children }: { children: ReactNode }) {
  return useSkinInside().over ? <>{children}</> : <OverPicture>{children}</OverPicture>;
}

function OverPicture({ children }: { children: ReactNode }) {
  const { drive, bases, page, edge, strong } = useSkinInside();
  const own = useSkinValue(drive, "dark", useBase("dark"), bases.page, page);
  const value = useMemo<SkinValue>(() => ({ ...own, over: true, edge, strong }), [own, edge, strong]);
  return <SkinContext.Provider value={value}>{children}</SkinContext.Provider>;
}

/**
 * La couleur d'ARRIVÉE d'un rôle, écrite : pour la prop d'une vue native qui ne s'anime pas (le texte grisé d'un champ, son
 * curseur). Le composant se rend une fois quand la peau change, au départ du fondu. Partout ailleurs : `styles`.
 */
export function useSettledColor(role: Role): string {
  const { drive, bases } = useSkinInside();
  const { arrivals, rest } = drive;
  const base = baseFor(bases, role);
  const watch = useCallback((tell: () => void) => {
    arrivals.add(tell);
    return () => { arrivals.delete(tell); };
  }, [arrivals]);
  return useSyncExternalStore(watch, () => toCss(rest()[base.rest() + roleAt(role)]));
}

/**
 * D'où lire la couleur du moment d'un rôle DANS un style ou des props animés :
 * `_WORKLET ? colorNow(now.value, from.value, was.value, turn.value, index) : rest()`. Les valeurs se lisent UNE À UNE dans
 * le worklet : rangées dans une fonction, Reanimated ne les verrait pas changer. Réservé aux pièces du kit qui dessinent un dégradé : partout
 * ailleurs, `styles` ne coûte rien de plus par vue.
 */
export function useColorSource(role: Role) {
  const { drive, bases } = useSkinInside();
  return useMemo(() => {
    const index = roleAt(role);
    const { value: from, was, turn, rest } = baseFor(bases, role);
    return { now: drive.now, from, was, turn, index, rest: () => drive.rest()[rest() + index] };
  }, [drive, bases, role]);
}

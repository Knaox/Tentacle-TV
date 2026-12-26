import { createContext, useCallback, useContext, useEffect, useMemo, useRef, useState, useSyncExternalStore, type ComponentType, type ReactNode } from "react";
import {
  Easing, ReduceMotion, runOnUI, useDerivedValue, useSharedValue, withTiming, type SharedValue,
} from "react-native-reanimated";

import { useTheme } from "@/theme/appThemeContext";
import { INK } from "./inkFace";
import { mixTrack, toCss } from "./mix";
import { baseOf, pack, roleAt, type Role, type SkinFace, type SkinMode } from "./roles";
import { useSkinStyles, type SkinBase, type SkinSource, type SkinStyles } from "./skinStyles";

/**
 * D'une peau à l'autre : la durée et la courbe de la maquette. Un fondu de couleurs ne déplace rien : il reste en
 * mouvement réduit.
 */
const CHANGE = { duration: 550, easing: Easing.bezier(0.23, 1, 0.32, 1), reduceMotion: ReduceMotion.Never };

export interface Skin {
  mode: SkinMode;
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
  /** Côté JavaScript : les peaux en jeu, et celle où l'on est ou va. */
  live: { faces: SkinFace[]; at: number };
  /** Prévient ceux qui lisent la couleur d'arrivée (`useSettledColor`). */
  arrivals: Set<() => void>;
}

interface SkinValue extends Skin {
  drive: SkinDrive;
  base: SkinBase;
}

const SkinContext = createContext<SkinValue | null>(null);

function useDrive(face: SkinFace): SkinDrive {
  const [live] = useState(() => ({ faces: [face], at: 0 }));
  const [arrivals] = useState(() => new Set<() => void>());
  const cache = useRef<{ face: SkinFace; packed: number[] } | null>(null);
  const rest = useCallback(() => {
    const worn = live.faces[live.at];
    if (cache.current?.face !== worn) cache.current = { face: worn, packed: pack(worn) };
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
    const steps = [...via, next].map(pack);
    runOnUI(() => {
      "worklet";
      // Repart de la couleur AFFICHÉE : changer d'avis en route ne saute pas.
      track.value = [mixTrack(track.value, place.value), ...steps];
      place.value = 0;
      place.value = withTiming(steps.length, CHANGE);
    })();
  }, [live, arrivals, place, track]);

  const [drive] = useState(() => ({ now, rest, track, place, live, arrivals, wear }));
  return drive;
}

/** Les styles d'un mode, sur une peau déjà conduite. */
function useSkinValue(drive: SkinDrive, mode: SkinMode): SkinValue {
  const modeRef = useRef(mode);
  modeRef.current = mode;
  const value = useSharedValue(baseOf(mode));
  const [base] = useState<SkinBase>(() => ({ value, rest: () => baseOf(modeRef.current) }));
  // Clair ↔ sombre : la même peau, l'autre moitié, d'un coup (tout l'écran bascule avec le système).
  useEffect(() => { value.value = baseOf(mode); }, [mode, value]);
  const styles = useSkinStyles(drive, base);
  return useMemo(() => ({
    mode, styles, drive, base,
    wear: drive.wear,
    color: (role) => toCss(drive.rest()[baseOf(mode) + roleAt(role)]),
  }), [mode, styles, drive, base]);
}

interface SkinProviderProps {
  /** La peau de l'écran ; la changer, c'est la vêtir en fondu. Absente : « Encre », ou celle qu'on portait déjà. */
  face?: SkinFace;
  /** `dark` : l'écran reste sombre en thème clair aussi (lecteur, « Qui regarde ? »). Absent : l'apparence de l'app. */
  mode?: SkinMode;
  children: ReactNode;
}

/** Un par écran. */
export function SkinProvider({ face, mode, children }: SkinProviderProps) {
  const theme = useTheme();
  const drive = useDrive(face ?? INK);
  const value = useSkinValue(drive, mode ?? theme.scheme);
  useEffect(() => { if (face) drive.wear(face); }, [drive, face]);
  return <SkinContext.Provider value={value}>{children}</SkinContext.Provider>;
}

function useSkinInside(): SkinValue {
  const skin = useContext(SkinContext);
  if (!skin) throw new Error("useSkin : cet écran n'a pas de <SkinProvider>.");
  return skin;
}

/**
 * La peau d'un écran, portée AILLEURS dans l'arbre : une feuille se dessine dans la coquille et garde les couleurs de
 * l'écran qui l'ouvre, fondus compris. Rend un composant à poser autour d'elle ; l'écran doit rester monté dessous.
 */
export function useSkinBridge(): ComponentType<{ children: ReactNode }> {
  const skin = useContext(SkinContext);
  return useCallback(({ children }: { children: ReactNode }) => (
    skin ? <SkinContext.Provider value={skin}>{children}</SkinContext.Provider> : <SkinProvider>{children}</SkinProvider>
  ), [skin]);
}

export function useSkin(): Skin {
  return useSkinInside();
}

/**
 * La peau suit un DOIGT : la page 1,3 d'une scène qu'on glisse porte la deuxième peau, à 30 % de la troisième.
 * `place` vit sur le fil d'interface (un défilement) ; `settled` est la page posée, dite par React.
 */
export function useFollowSkin(faces: SkinFace[], place: SharedValue<number>, settled: number): void {
  // Un à un : `drive` entier dans un worklet y emporterait `live`, que React écrit, et Reanimated le figerait.
  const { track, place: target, live, arrivals } = useSkinInside().drive;
  useEffect(() => {
    if (faces.length === 0) return;
    live.faces = faces;
    live.at = Math.min(Math.max(0, settled), faces.length - 1);
    const packed = faces.map(pack);
    runOnUI(() => {
      "worklet";
      track.value = packed;
    })();
  // La page posée se suit au rendu, juste dessous.
  // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [track, live, faces]);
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
 * l'écran, qui continue de la conduire ; en sombre, c'est l'écran lui-même, et rien de plus.
 */
export function DarkSkin({ children }: { children: ReactNode }) {
  const { mode } = useSkinInside();
  return mode === "dark" ? <>{children}</> : <DarkOverLight>{children}</DarkOverLight>;
}

function DarkOverLight({ children }: { children: ReactNode }) {
  const { drive } = useSkinInside();
  const value = useSkinValue(drive, "dark");
  return <SkinContext.Provider value={value}>{children}</SkinContext.Provider>;
}

/**
 * La couleur d'ARRIVÉE d'un rôle, écrite : pour la prop d'une vue native qui ne s'anime pas (le texte grisé d'un champ, son
 * curseur). Le composant se rend une fois quand la peau change, au départ du fondu. Partout ailleurs : `styles`.
 */
export function useSettledColor(role: Role): string {
  const { drive, base } = useSkinInside();
  const { arrivals, rest } = drive;
  const watch = useCallback((tell: () => void) => {
    arrivals.add(tell);
    return () => { arrivals.delete(tell); };
  }, [arrivals]);
  return useSyncExternalStore(watch, () => toCss(rest()[base.rest() + roleAt(role)]));
}

/**
 * D'où lire la couleur du moment d'un rôle DANS un style ou des props animés :
 * `_WORKLET ? now.value[from.value + index] : rest()`. Réservé aux pièces du kit qui dessinent un dégradé : partout
 * ailleurs, `styles` ne coûte rien de plus par vue.
 */
export function useColorSource(role: Role) {
  const { drive, base } = useSkinInside();
  return useMemo(() => {
    const index = roleAt(role);
    return { now: drive.now, from: base.value, index, rest: () => drive.rest()[base.rest() + index] };
  }, [drive, base, role]);
}

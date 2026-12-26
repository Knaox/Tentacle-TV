/**
 * Le décor d'un écran qui s'ouvre d'une image. L'affiche a grandi jusqu'à lui : tant qu'il n'est pas AFFICHÉ, elle reste,
 * floutée, à la même place et à la même taille, et il s'y fond en arrivant. Un décor qui ne vient jamais la garde. Ni trou,
 * ni fond nu. Hors d'une pile, ou sans image de départ (un lien), il n'y a que le décor.
 */
import { useCallback, useEffect, useState, type ReactNode } from "react";
import { StyleSheet } from "react-native";
import { Image } from "expo-image";
import type { OriginImage } from "./originRegistry";
import { useScreenHandle } from "./screenContext";

const BLUR = 22;
/** Le temps que le décor finisse de s'y fondre : après, l'affiche floutée ne sert plus. */
const MELT_MS = 700;

/** L'image d'où l'on vient, pour un squelette ou une page sans décor. */
export function useOpeningImage(): OriginImage | null {
  return useScreenHandle()?.entry.standIn ?? null;
}

interface OpeningArtProps {
  /** Aucun décor ne viendra : l'affiche floutée est le décor. */
  final?: boolean;
}

/** L'affiche de départ, floutée, cadrée comme celle qui grandit : par le haut, sur toute la largeur. */
export function OpeningArt({ final = false }: OpeningArtProps) {
  const entry = useScreenHandle()?.entry ?? null;
  const image = entry?.standIn ?? null;
  const scene = entry?.scene ?? null;
  const [displayed, setDisplayed] = useState(false);
  useEffect(() => {
    if (!scene || !displayed) return;
    if (final) scene.shown();
    else scene.standsIn();
  }, [scene, displayed, final]);
  if (!image) return null;
  return (
    <Image
      source={image} style={StyleSheet.absoluteFill} contentFit="cover" contentPosition="top" blurRadius={BLUR}
      transition={0} priority="high" cachePolicy="memory-disk" accessible={false} onDisplay={() => setDisplayed(true)}
    />
  );
}

interface ArrivingArtProps {
  /** Rend le décor, avec de quoi dire qu'il est affiché (`onDisplay` d'`expo-image`). */
  children: (onDisplay: () => void) => ReactNode;
}

export function ArrivingArt({ children }: ArrivingArtProps) {
  const scene = useScreenHandle()?.entry.scene ?? null;
  const [arrived, setArrived] = useState(false);
  const [melted, setMelted] = useState(false);
  const onDisplay = useCallback(() => { setArrived(true); scene?.shown(); }, [scene]);
  useEffect(() => {
    if (!arrived) return undefined;
    const timer = setTimeout(() => setMelted(true), MELT_MS);
    return () => clearTimeout(timer);
  }, [arrived]);
  return <>{melted ? null : <OpeningArt />}{children(onDisplay)}</>;
}

/** Un décor dessiné par l'écran lui-même (une affiche floutée, une salle) : posé, il lève l'image de départ. */
export function ArtInPlace({ children }: { children: ReactNode }) {
  const scene = useScreenHandle()?.entry.scene ?? null;
  useEffect(() => { scene?.shown(); }, [scene]);
  return <>{children}</>;
}

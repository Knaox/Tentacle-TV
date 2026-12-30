import { useEffect, useState } from "react";

const ALL = Number.POSITIVE_INFINITY;

/**
 * La SCÈNE D'ABORD, à l'arrivée sur une page : elle se monte seule, puis les
 * rangées, une par image. React Native sert toutes les images d'une seule
 * file, dans l'ordre des demandes (`RCTImageLoader`, quatre à la fois) :
 * montée avec les rangées, l'image de la scène y attendait son tour parmi
 * leurs affiches, et la couleur de la page restait nue — à la première visite,
 * avant que les affiches ne soient en cache. Et la scène, prête, ne retient
 * plus son affichage pour le montage des rangées.
 *
 * Aucune attente : la première rangée vient à l'image suivante. Une seule fois
 * dans la vie de la page : ce qui est monté le reste (le focus y est peut-être),
 * et des rangées de plus se montent à leur arrivée. Une page qui s'affiche sans
 * scène (`shown`, sans `scene`) monte tout, même si un titre arrive ensuite.
 *
 * Rend le nombre de rangées à monter.
 */
export function useRowsAfterScene({ shown, scene, rows }: {
  /** La page montre son contenu (ni chargement, ni erreur). */
  shown: boolean;
  scene: boolean;
  rows: number;
}): number {
  const [released, setReleased] = useState(0);
  const alone = shown && !scene;
  useEffect(() => {
    if (!shown || released === ALL) return undefined;
    if (alone) {
      setReleased(ALL);
      return undefined;
    }
    const frame = requestAnimationFrame(() => setReleased(released >= rows ? ALL : released + 1));
    return () => cancelAnimationFrame(frame);
  }, [shown, alone, released, rows]);
  return alone ? ALL : released;
}

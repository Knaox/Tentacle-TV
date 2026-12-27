/** Les couleurs de la pochette en cours, pour ce qui les porte : « À l'écoute », le pied d'Octave sur tablette. */
import { useLook, type SkinFace } from "@/kit";
import { useCover } from "./useCover";
import { useMusic, useMusicKey } from "./useMusic";

export function useMusicFace(): SkinFace | undefined {
  const key = useMusicKey();
  const cover = useCover(useMusic((view) => view.artwork), useMusic((view) => view.snapshot.current?.artworkUrl));
  return useLook({ id: key ? `music:${key}` : "", pictures: cover ? [cover] : [] });
}

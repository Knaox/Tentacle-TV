/** Les couleurs d'une page : celles de sa pochette, tirées par le moteur. Sans pochette, celles du profil. */
import { useMemo } from "react";
import { aimLook, useLook, type SkinFace } from "@/kit";
import { useShownArtworkUrl } from "../../offline/useKeptMusic";
import { useArtworkResolver, type ArtworkResolver } from "../env/pagesEnv";

const lookOf = (id: string | null, picture: string | null) => (id && picture ? { id: `cover:${id}`, pictures: [picture] } : { id: "", pictures: [] });

export function useCoverFace(id: string | null, url: string | null | undefined): SkinFace | undefined {
  const resolve = useArtworkResolver();
  const picture = resolve(useShownArtworkUrl(url));
  return useLook(useMemo(() => lookOf(id, picture), [id, picture]));
}

/** Le doigt se pose sur une carte : sa page s'ouvrira déjà à ses couleurs. */
export function aimCover(id: string | null, url: string | null | undefined, resolve: ArtworkResolver): void {
  const look = lookOf(id, resolve(url));
  if (look.id) aimLook(look);
}

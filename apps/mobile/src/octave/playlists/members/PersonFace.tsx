/** Le visage d'une personne d'une playlist : la photo de son compte, sinon son initiale. */
import type { MusicPlaylistPerson } from "@tentacle-tv/shared/music";
import { Face } from "@/kit";
import { useJellyfinBase } from "@/session/useAppSession";

export function PersonFace({ person: { userId, name, imageTag }, size }: { person: MusicPlaylistPerson; size: number }) {
  const base = useJellyfinBase();
  // Une photo changée change d'étiquette, donc d'adresse : le cache ne ressert pas l'ancienne.
  const tag = imageTag ? `&tag=${encodeURIComponent(imageTag)}` : "";
  const picture = imageTag === null ? null : `${base}/Users/${encodeURIComponent(userId)}/Images/Primary?maxWidth=${Math.round(size * 3)}&quality=85${tag}`;
  return <Face picture={picture} name={name} size={size} />;
}

/** Le visage d'une personne d'une playlist : la photo de son compte, sinon son initiale. */
import { useJellyfinClient } from "@tentacle-tv/api-client";
import type { MusicPlaylistPerson } from "@tentacle-tv/shared/music";
import { Face } from "@/kit";

export function PersonFace({ person: { userId, name, imageTag }, size }: { person: MusicPlaylistPerson; size: number }) {
  const client = useJellyfinClient();
  // Une photo changée change d'étiquette, donc d'adresse : le cache ne ressert pas l'ancienne.
  const tag = imageTag ? `&tag=${encodeURIComponent(imageTag)}` : "";
  const picture = imageTag === null ? null : `${client.getBaseUrl()}/Users/${encodeURIComponent(userId)}/Images/Primary?maxWidth=${Math.round(size * 3)}&quality=85${tag}`;
  return <Face picture={picture} name={name} size={size} />;
}

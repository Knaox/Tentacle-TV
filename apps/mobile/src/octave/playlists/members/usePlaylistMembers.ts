/**
 * Octave mobile — les PERSONNES d'une playlist partagée (`octave.music` › `playlistMembers`) et leurs gestes : ajouter quelqu'un,
 * changer ce qu'il peut faire, le retirer, la quitter. Le serveur décide de tout ; la réponse d'un geste est le nouveau partage.
 */
import { useState } from "react";
import { useCoreQuery } from "@tentacle-tv/api-client";
import type { MusicPlaylistMemberRight, MusicPlaylistPerson, MusicPlaylistSharing } from "@tentacle-tv/shared/music";
import { octaveAsk } from "../../gestures/octaveAsk";

/** Du plus faible au plus fort : chaque droit contient les précédents. */
export const MEMBER_RIGHTS: readonly MusicPlaylistMemberRight[] = ["read", "add", "remove"];

export interface PlaylistMembers {
  sharing: MusicPlaylistSharing | null;
  loading: boolean;
  /** La lecture a échoué (un compte qui ne peut pas partager : invité, « voir en tant que »). */
  unreadable: boolean;
  /** Les comptes à qui partager encore, pour le propriétaire. */
  free: readonly MusicPlaylistPerson[];
  searching: boolean;
  busy: boolean;
  failed: boolean;
  add: (userId: string, right: MusicPlaylistMemberRight) => Promise<void>;
  setRight: (userId: string, right: MusicPlaylistMemberRight) => Promise<void>;
  remove: (userId: string) => Promise<void>;
  leave: () => Promise<boolean>;
}

export function usePlaylistMembers(id: string): PlaylistMembers {
  const asked = useCoreQuery({ domain: "octave", type: "music", call: "playlistMembers", id });
  const [said, setSaid] = useState<MusicPlaylistSharing | null>(null);
  const sharing = said ?? (asked.data as MusicPlaylistSharing | undefined) ?? null;
  const owner = sharing?.role === "owner";
  const people = useCoreQuery(owner ? { domain: "octave", type: "music", call: "playlistMemberCandidates" } : null);
  const [busy, setBusy] = useState(false);
  const [failed, setFailed] = useState(false);
  const taken = new Set(sharing?.members.map((one) => one.userId));

  const run = async (gesture: () => Promise<unknown>): Promise<boolean> => {
    setBusy(true);
    setFailed(false);
    const answer = await gesture();
    setBusy(false);
    setFailed(answer === null);
    if (answer && typeof answer === "object" && "role" in answer) setSaid(answer as MusicPlaylistSharing);
    return answer !== null;
  };
  const setRight = async (userId: string, right: MusicPlaylistMemberRight) => void (await run(() => octaveAsk({ type: "music", call: "setPlaylistMember", id, userId, right })));
  return {
    sharing,
    loading: asked.status === "loading",
    unreadable: asked.status === "refused",
    free: owner ? ((people.data as MusicPlaylistPerson[] | undefined) ?? []).filter((one) => !taken.has(one.userId)) : [],
    searching: people.status === "loading",
    busy,
    failed,
    add: setRight,
    setRight,
    remove: async (userId) => void (await run(() => octaveAsk({ type: "music", call: "removePlaylistMember", id, userId }))),
    leave: () => run(() => octaveAsk({ type: "music", call: "leavePlaylist", id })),
  };
}

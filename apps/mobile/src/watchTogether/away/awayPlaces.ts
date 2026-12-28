/** Où la soirée se rappelle à soi : partout, sauf là où elle est déjà à l'écran, et sauf dans la musique. Pur. */
import { isPlayerPath } from "@tentacle-tv/shared";
import { HALL } from "../session/roomAddresses";

export interface AwayPlace {
  /** Les messages reçus paraissent en passant. */
  notes: boolean;
  /** La pastille du chat, d'où l'on y revient. */
  door: boolean;
}

const NOWHERE: AwayPlace = { notes: false, door: false };

/** « À l'écoute » est de la musique, même ouvert depuis les films ; les autres prennent tout l'écran, ou viennent avant qu'on soit chez soi. */
const ELSEWHERE = ["/listening", "/trailer", "/who-is-watching", "/login", "/register", "/server-setup", "/forgot-password", "/quick-connect"];

/** Octave ouvert par un lien garde le mode des films : son adresse compte autant que le mode. */
const isMusic = (path: string): boolean => path === "/octave" || path.startsWith("/octave/");

export function awayPlace(path: string, { inRoom, music }: { inRoom: boolean; music: boolean }): AwayPlace {
  if (!inRoom || music || isMusic(path) || isPlayerPath(path) || ELSEWHERE.includes(path)) return NOWHERE;
  // La salle a son propre bouton du chat ; un message y paraît quand même : au téléphone, la conversation y est une feuille fermée.
  return { notes: true, door: path !== HALL };
}

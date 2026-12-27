/**
 * LANCER UN TITRE, d'où que ce soit : la seule porte du lecteur.
 *
 *   const play = usePlay(episodeId);
 *   <Button kind="action" onPressIn={play.aim} onPress={play.open}>Reprendre</Button>
 *
 * `aimPlayer` part quand le doigt SE POSE : le moteur demande déjà le titre et son flux, et l'ouverture trouve les
 * réponses prêtes (un tiers de seconde gagné). Un doigt qui glisse ailleurs ne coûte rien. `openPlayer` ouvre ; il vise
 * lui-même si personne ne l'a fait.
 *
 * Le lecteur ouvert, s'il y en a un, se déclare ici : une notification tapée en pleine lecture doit le quitter sans le
 * connaître, sinon la fiche s'empilait par-dessus et le film continuait dessous.
 */
import { useMemo } from "react";
import { router, type Href } from "expo-router";
import { askCore, readyCoreDoor } from "@tentacle-tv/api-client";
import type { PlayerTarget } from "@tentacle-tv/core/generated/PlayerTarget";
import { playerSetup } from "./session/playerSetup";
import { playerHref } from "./session/playerAddress";

/** Ce qui se lance. Une série aussi : le moteur ouvre alors son épisode à lire. */
export interface PlayTarget {
  itemId: string;
  /** La version choisie sur la fiche ; absente : celle que Jellyfin lirait. */
  version?: string | null;
  /** Un instant précis, en secondes ; absent : la reprise du compte. `0` : depuis le début. */
  startSeconds?: number | null;
  /** « Regarder en ligne » : le fichier gardé sur l'appareil est laissé de côté. */
  fromServer?: boolean;
}

export type Playable = string | PlayTarget;

const targetOf = (what: Playable): PlayTarget => (typeof what === "string" ? { itemId: what } : what);

/** La même visée, pour le moteur : ouvrir ce qu'on a visé exige la même demande. */
export function engineTarget({ itemId, version, startSeconds, fromServer }: PlayTarget): PlayerTarget {
  return { itemId, version: version ?? null, startSeconds: startSeconds ?? null, fromServer: fromServer ?? false };
}

/** Le doigt se pose sur « Lire » : préparer la lecture. Sans moteur prêt, ou refusé : rien ne se passe. */
export function aimPlayer(what: Playable): void {
  const door = readyCoreDoor();
  if (door) void askCore(door, { domain: "playback", type: "aimSession", target: engineTarget(targetOf(what)), setup: playerSetup() });
}

/** Qui peut garder un titre au lieu de le lancer : la salle de « Regarder ensemble », tant qu'on y est seul. */
let guard: ((target: PlayTarget) => boolean) | null = null;

export function guardPlayer(holds: (target: PlayTarget) => boolean): () => void {
  guard = holds;
  return () => { if (guard === holds) guard = null; };
}

/**
 * Ouvre le lecteur sur ce titre. Depuis un lecteur, il prend la place du précédent. `asked: "room"` : c'est la salle qui le
 * lance, elle ne le garde pas.
 */
export function openPlayer(what: Playable, by?: { asked: "room" }): void {
  const target = targetOf(what);
  if (!by && current === null && guard?.(target)) return;
  aimPlayer(target);
  const href = playerHref(target) as Href;
  if (current === null) router.push(href);
  else router.replace(href);
}

/** Les deux gestes d'un bouton « Lire », stables tant que le titre ne change pas. */
export function usePlay(what: Playable): { aim: () => void; open: () => void } {
  const { itemId, version, startSeconds, fromServer } = targetOf(what);
  return useMemo(() => {
    const target: PlayTarget = { itemId, version, startSeconds, fromServer };
    return { aim: () => aimPlayer(target), open: () => openPlayer(target) };
  }, [itemId, version, startSeconds, fromServer]);
}

type Release = () => void;

let current: Release | null = null;

/** Inscrit le lecteur qui vient de s'ouvrir ; rend sa désinscription. Un seul à la fois : le suivant le remplace. */
export function registerOpenPlayer(release: Release): () => void {
  current = release;
  return () => {
    if (current === release) current = null;
  };
}

/** Éteint le lecteur ouvert (image dans l'image et écran verrouillé compris) ; vrai s'il y en avait un. */
export function releaseOpenPlayer(): boolean {
  const release = current;
  if (release === null) return false;
  current = null;
  release();
  return true;
}

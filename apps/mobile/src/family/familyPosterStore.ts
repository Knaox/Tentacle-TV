import { useSyncExternalStore } from "react";
import type { Router } from "expo-router";
import { releaseOpenPlayer } from "@/player/openPlayer";

/**
 * La demande d'ouvrir l'AFFICHE d'une invitation précise — la cloche, un
 * push ou la page de la Famille la posent ; l'hôte de l'affiche (monté à la
 * racine) la lit, relit la Famille au serveur, puis l'efface. Un magasin de
 * module : l'appelant et l'affiche vivent dans des branches de l'arbre qui ne
 * se connaissent pas, et un push de démarrage à froid arrive avant elle.
 *
 * L'identifiant ne fait que CHOISIR parmi les invitations que le serveur rend
 * à la session : jamais il n'est envoyé tel quel au serveur.
 */

let requestedId: string | null = null;
const listeners = new Set<() => void>();

function emit() {
  for (const listener of listeners) listener();
}

export function requestFamilyPoster(invitationId: string): void {
  requestedId = invitationId;
  emit();
}

export function clearFamilyPosterRequest(): void {
  if (requestedId === null) return;
  requestedId = null;
  emit();
}

function subscribe(listener: () => void) {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

export function useFamilyPosterRequest(): string | null {
  return useSyncExternalStore(subscribe, () => requestedId, () => null);
}

/**
 * « X vous invite… », touchée dans la cloche ou en push : l'affiche de CETTE invitation (le moteur l'a reconnue). En
 * pleine lecture, le lecteur est d'abord quitté, comme pour toute notification : elle ne se montre jamais sur lui.
 */
export function openFamilyPoster(router: Router, invitationId: string): void {
  if (releaseOpenPlayer() && router.canDismiss()) router.dismiss();
  requestFamilyPoster(invitationId);
}

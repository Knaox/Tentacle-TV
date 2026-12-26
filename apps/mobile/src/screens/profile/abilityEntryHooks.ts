import type { SettingsAbility } from "@tentacle-tv/shared";
import { mayShow, useAccountAbilities, useFunctionHere } from "@tentacle-tv/api-client";

/**
 * Ce que les réglages lisent des DROITS de la session — l'ADAPTATEUR vers
 * `useAccountAbilities()` + `mayShow(state, ability, legacy)` de l'api-client
 * (session « droits-mobile », lot du 2026-10-20, capacité `account.abilities`).
 * BRANCHÉ : un serveur sans la capacité rend le comportement d'avant (tous les
 * droits, l'administrateur selon son profil) ; pendant la lecture des droits, rien.
 */

const ABILITIES: readonly SettingsAbility[] = ["tickets", "manageAccount", "pairDevices", "push", "invites"];

export interface SessionAbilities {
  abilities: ReadonlySet<SettingsAbility>;
  /** Administrateur (le droit `administrator` du serveur ; d'avant : la politique Jellyfin du profil). */
  isAdmin: boolean;
}

const NO_ABILITIES: SessionAbilities = { abilities: new Set(), isAdmin: false };

export function useSessionAbilities(legacyIsAdmin: boolean): SessionAbilities {
  const state = useAccountAbilities();
  // Session directe (un Jellyfin, sans serveur Tentacle) : rien de ce que gère le compte Tentacle — mot de
  // passe, suppression, notifications poussées, support, invitations, sessions — n'existe ; l'écran
  // d'aujourd'hui ne sait jumeler une TV que par le serveur, lui aussi.
  const managed = useFunctionHere("account.manage");
  if (!managed) return NO_ABILITIES;
  // Pendant la lecture des droits : rien ne s'affiche (jamais un geste montré puis retiré).
  const abilities = new Set<SettingsAbility>(
    state.kind === "pending" ? [] : ABILITIES.filter((a) => mayShow(state, a, a === "invites" ? legacyIsAdmin : true)),
  );
  return { abilities, isAdmin: mayShow(state, "administrator", legacyIsAdmin) };
}

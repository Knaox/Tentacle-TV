import { router } from "expo-router";

/** « Changer de profil », d'où qu'on soit. `profileId` : un visage déjà choisi — son code, ou son ouverture. */
export function openProfileSwitcher(profileId?: unknown): void {
  // Un `onPress` passe son évènement : seul un identifiant compte.
  const profile = typeof profileId === "string" ? profileId : null;
  router.push((profile ? `/who-is-watching?profile=${encodeURIComponent(profile)}` : "/who-is-watching") as never);
}

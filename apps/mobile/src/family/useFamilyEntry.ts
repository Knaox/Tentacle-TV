import { useFamilyPage } from "./useFamilyPage";

/**
 * L'entrée « Famille » : montrée si la page a quelque chose à dire, avec le nombre d'invitations reçues. Rien tant que le
 * moteur n'a pas répondu ; en échec, l'entrée reste, et la page dit l'erreur.
 */
export function useFamilyEntry(): { shown: boolean; invitations: number } {
  const page = useFamilyPage();
  if (page.status === "refused") return { shown: true, invitations: 0 };
  return { shown: page.data != null && !page.data.empty, invitations: page.data?.received.length ?? 0 };
}

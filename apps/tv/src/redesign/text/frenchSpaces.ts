/**
 * La ponctuation française ne passe jamais seule à la ligne : l'espace qui la précède (ou suit le guillemet ouvrant)
 * devient insécable. Sans effet sur un texte qui n'en a pas ; rejouer la règle ne change rien.
 */
const BEFORE = / (?=[?!:;%»€])/g;
const AFTER = /« /g;

export function frenchSpaces(text: string): string {
  return text.replace(BEFORE, "\u00a0").replace(AFTER, "«\u00a0");
}

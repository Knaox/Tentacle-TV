/**
 * Une valeur venue d'un client, prête pour un journal. Sans retour à la ligne, elle ne peut
 * pas y forger une fausse entrée (`abc\n[auth] admin connecté`) : tout identifiant, nom ou
 * champ reçu d'une requête passe par ici avant d'entrer dans un message de `console` ou de
 * `request.log`.
 *
 * Les fins de ligne sont RETIRÉES (et non remplacées par une espace) : c'est la forme que
 * l'analyse de CodeQL reconnaît comme assainissement (`js/log-injection`).
 */
export function forLog(value: unknown): string {
  return String(value).replace(/[\r\n\u2028\u2029]/g, "");
}

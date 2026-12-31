/**
 * UN BLOC LU D'UNE TRAITE par le lecteur d'écran (un titre, une ligne à lire) :
 * `<View {...SPOKEN} accessibilityLabel=…>`. Jamais une cible du focus.
 *
 * Un module par plateforme (`spoken.android.ts`), parce que le même mot n'y dit
 * pas la même chose : ici `accessible` ne fait que regrouper la lecture.
 */
export const SPOKEN = { accessible: true } as const;

/** Le module natif qui ouvre la liste des récepteurs. */
export interface AirPlayPicker { showPicker(): void }

/**
 * De quoi ouvrir la liste depuis un bouton. La méthode native ne se donne jamais telle quelle à `onPress` : React Native lui
 * passerait l'évènement du doigt, et un argument de trop y lève une exception Objective-C qui ferme l'app.
 */
export const pickerOf = (module: AirPlayPicker | undefined): (() => void) | null =>
  module ? () => module.showPicker() : null;

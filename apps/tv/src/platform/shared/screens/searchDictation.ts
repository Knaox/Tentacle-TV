/** La dictée de la recherche, telle que la plateforme l'offre (`SearchView`). */
export interface SearchDictation {
  /** `system` : le système dicte ; `systemAndKey`, `key` : l'app sait écouter, sa touche micro est au clavier. */
  dictation: "system" | "key" | "systemAndKey";
  /** Ce que dit la ligne sous le clavier à la place du geste (clé i18n) ; `null` : rien, cet appareil ne dicte pas. */
  note?: string | null;
  /** Le micro de l'app écoute. */
  listening?: boolean;
  onMic?: () => void;
  /** Écouter sans que la touche ait été pressée : la télécommande l'a demandé. Absent tant qu'on ignore si l'appareil sait écouter. */
  listen?: () => void;
}

import type { PairingLanguage } from "./pairingTypes";

/** Les langues de l'interface, chacune écrite dans la sienne. */
export const LANGUAGES: ReadonlyArray<{ code: PairingLanguage; label: string }> = [
  { code: "fr", label: "Français" },
  { code: "en", label: "English" },
];

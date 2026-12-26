/** Le chemin d'un code qu'on pose : l'actuel s'il est exigé, le nouveau, puis encore une fois. Rien n'en est gardé. */
export type PinStep = "current" | "next" | "again";

export interface PinEntry {
  step: PinStep;
  digits: string;
  current: string | null;
  next: string | null;
  /** On retire le code : l'actuel suffit. */
  removing: boolean;
}

const LENGTH = 4;

export function startPin(needsCurrent: boolean, removing = false): PinEntry {
  return { step: needsCurrent ? "current" : "next", digits: "", current: null, next: null, removing };
}

export function erase(entry: PinEntry): PinEntry {
  return { ...entry, digits: entry.digits.slice(0, -1) };
}

/** Ce qui part au moteur, une fois tout saisi. */
export interface PinOrder {
  current: string | null;
  next: string | null;
}

export type PinMove = { entry: PinEntry; order?: PinOrder; mismatch?: true };

/** Un chiffre de plus ; au quatrième, l'étape suivante, ou l'envoi. Deux saisies différentes : on reprend au nouveau. */
export function typeDigit(entry: PinEntry, digit: string): PinMove {
  if (entry.digits.length >= LENGTH) return { entry };
  const digits = entry.digits + digit;
  if (digits.length < LENGTH) return { entry: { ...entry, digits } };
  if (entry.step === "current") {
    if (entry.removing) return { entry: { ...entry, digits }, order: { current: digits, next: null } };
    return { entry: { ...entry, step: "next", digits: "", current: digits } };
  }
  if (entry.step === "next") return { entry: { ...entry, step: "again", digits: "", next: digits } };
  if (digits !== entry.next) return { entry: { ...entry, step: "next", digits: "", next: null }, mismatch: true };
  return { entry: { ...entry, digits }, order: { current: entry.current, next: digits } };
}

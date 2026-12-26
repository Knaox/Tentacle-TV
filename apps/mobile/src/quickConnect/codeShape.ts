/** Le code tel qu'on le lit et qu'on le tape : son allure, jamais sa validité (le moteur la juge). Module PUR. */

/** « 482913 » → « 482 913 » ; « K7QF2M9H » → « K7QF-2M9H ». */
export function spaced(code: string): string {
  if (code.length === 6) return `${code.slice(0, 3)} ${code.slice(3)}`;
  if (code.length === 8) return `${code.slice(0, 4)}-${code.slice(4)}`;
  return code;
}

/** Lu à voix haute chiffre par chiffre, pas comme un nombre. */
export function spelled(code: string): string {
  return [...code].join(" ");
}

/** Le dernier chiffre d'un code de `length` chiffres vient d'être tapé : la demande part sans bouton. */
export function lastDigitTyped(before: string, now: string, length: number): boolean {
  const digits = (text: string) => text.replace(/[\s-]/g, "");
  const typed = digits(now);
  return typed.length === length && /^\d+$/.test(typed) && digits(before).length < length;
}

/** « 1:52 ». */
export function clock(seconds: number): string {
  return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, "0")}`;
}
